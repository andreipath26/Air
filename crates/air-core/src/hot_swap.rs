//! Warm, bounded rustc metadata verification for short AIR coding loops.
//!
//! Initializes a private scratch workspace in /dev/shm when available and
//! precompiles workspace libraries offline once. Subsequent candidate checks
//! invoke rustc directly against the cached .rlib artifacts; no Cargo lock is
//! taken in the per-candidate loop. This verifies compilation, not execution.

use crate::{
    compiler_repair::{parse_json_diagnostics, CompilerDiagnostic},
    sandbox::{run_sandboxed, EnforcementReport, SandboxConfig},
};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    error::Error,
    ffi::{OsStr, OsString},
    fmt, fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        atomic::{AtomicU64, Ordering},
        Mutex, OnceLock,
    },
    time::{Duration, Instant},
};

pub const DEFAULT_EDITION: &str = "2021";
pub const MAX_SOURCE_BYTES: usize = 1_048_576;
pub const DEFAULT_CACHE_CAPACITY: usize = 128;
const REQUIRED_WORKSPACE_RLIBS: &[&str] = &["air_core", "air_weights"];

#[derive(Debug)]
pub enum HotSwapError {
    Io(std::io::Error),
    CargoUnavailable(std::io::Error),
    PreparationFailed(String),
    NoPrecompiledRlibs(PathBuf),
    InvalidEdition,
    SourceTooLarge,
    CachePoisoned,
    RustcUnavailable(std::io::Error),
    SandboxLaunch(std::io::Error),
}

impl fmt::Display for HotSwapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "hot-swap workspace I/O error: {e}"),
            Self::CargoUnavailable(e) => write!(f, "cargo is needed once to prepare rlibs: {e}"),
            Self::PreparationFailed(e) => write!(f, "offline workspace preparation failed: {e}"),
            Self::NoPrecompiledRlibs(path) => {
                write!(f, "no usable precompiled rlibs in {}", path.display())
            }
            Self::InvalidEdition => f.write_str("unsupported Rust edition"),
            Self::SourceTooLarge => f.write_str("Rust source exceeds the 1 MiB verification limit"),
            Self::CachePoisoned => f.write_str("hot-swap cache lock is poisoned"),
            Self::RustcUnavailable(e) => write!(f, "could not start rustc: {e}"),
            Self::SandboxLaunch(e) => write!(f, "could not start sandboxed rustc: {e}"),
        }
    }
}
impl Error for HotSwapError {}
impl From<std::io::Error> for HotSwapError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

#[derive(Debug, Clone)]
pub struct CompileOutcome {
    pub success: bool,
    pub cache_hit: bool,
    pub elapsed: Duration,
    pub artifact: Option<PathBuf>,
    pub diagnostics: Vec<CompilerDiagnostic>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    pub output_truncated: bool,
    pub enforcement: EnforcementReport,
}

#[derive(Debug, Clone)]
pub struct TestRunOutcome {
    pub compiled: bool,
    pub passed: bool,
    pub compile_elapsed: Duration,
    pub execution_elapsed: Option<Duration>,
    pub diagnostics: Vec<CompilerDiagnostic>,
    pub compile_stdout: String,
    pub compile_stderr: String,
    pub execution_stdout: String,
    pub execution_stderr: String,
    pub timed_out: bool,
    pub compile_enforcement: EnforcementReport,
    pub execution_enforcement: Option<EnforcementReport>,
}

#[derive(Debug, Clone)]
struct CacheEntry {
    success: bool,
    artifact: Option<PathBuf>,
    diagnostics: Vec<CompilerDiagnostic>,
    stdout: String,
    stderr: String,
    timed_out: bool,
    output_truncated: bool,
    enforcement: EnforcementReport,
}

#[derive(Default)]
struct CompileCache {
    entries: HashMap<[u8; 32], CacheEntry>,
    order: VecDeque<[u8; 32]>,
}

pub struct WarmRustVerifier {
    scratch: PathBuf,
    exec_scratch: PathBuf,
    deps_dir: PathBuf,
    externs: Vec<(String, PathBuf)>,
    rustc_program: PathBuf,
    rustc_sysroot: Option<PathBuf>,
    edition: String,
    cache_capacity: usize,
    instance_id: u64,
    sequence: AtomicU64,
    cache: Mutex<CompileCache>,
}

static PREPARED_WORKSPACES: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
static NEXT_VERIFIER_ID: AtomicU64 = AtomicU64::new(0);

fn allow_rustc_read_paths(config: &mut SandboxConfig) {
    if let Some(home) = std::env::var_os("HOME") {
        let home = PathBuf::from(home);
        config.allow_readonly_path(home.join(".rustup"));
        config.allow_readonly_path(home.join(".cargo"));
    }
    if let Some(rustup_home) = std::env::var_os("RUSTUP_HOME") {
        config.allow_readonly_path(PathBuf::from(rustup_home));
    }
    if let Some(cargo_home) = std::env::var_os("CARGO_HOME") {
        config.allow_readonly_path(PathBuf::from(cargo_home));
    }
}

impl WarmRustVerifier {
    /// Prepare workspace rlibs once, then keep direct rustc invocations warm.
    /// Preparation is offline and only happens when the required workspace
    /// libraries are missing from target/debug/deps.
    pub fn initialize(workspace_root: impl AsRef<Path>) -> Result<Self, HotSwapError> {
        Self::initialize_with(workspace_root, DEFAULT_EDITION, DEFAULT_CACHE_CAPACITY)
    }

    pub fn initialize_with(
        workspace_root: impl AsRef<Path>,
        edition: &str,
        cache_capacity: usize,
    ) -> Result<Self, HotSwapError> {
        if !supported_edition(edition) {
            return Err(HotSwapError::InvalidEdition);
        }
        let workspace_root = workspace_root.as_ref().canonicalize()?;
        let deps_dir = target_deps_dir(&workspace_root);
        prepare_workspace_once(&workspace_root, &deps_dir)?;
        Self::from_prebuilt_artifacts(&workspace_root, &deps_dir, edition, cache_capacity)
    }

    /// Open an already-built artifact directory. Useful for embedded launchers
    /// and tests running under Cargo, where invoking nested Cargo would contend
    /// for the outer build lock.
    pub fn from_prebuilt_artifacts(
        workspace_root: impl AsRef<Path>,
        deps_dir: impl AsRef<Path>,
        edition: &str,
        cache_capacity: usize,
    ) -> Result<Self, HotSwapError> {
        if !supported_edition(edition) {
            return Err(HotSwapError::InvalidEdition);
        }
        let _workspace_root = workspace_root.as_ref().canonicalize()?;
        let deps_dir = deps_dir.as_ref().canonicalize()?;
        let externs = discover_rlibs(&deps_dir)?;
        let scratch = select_scratch_workspace()?;
        let exec_scratch = select_exec_scratch_workspace()?;
        let toolchain = discover_rustc_toolchain()?;
        Ok(Self {
            scratch,
            exec_scratch,
            deps_dir,
            externs,
            rustc_program: toolchain.program,
            rustc_sysroot: toolchain.sysroot,
            edition: edition.to_owned(),
            cache_capacity: cache_capacity.max(1),
            instance_id: NEXT_VERIFIER_ID.fetch_add(1, Ordering::Relaxed),
            sequence: AtomicU64::new(0),
            cache: Mutex::new(CompileCache::default()),
        })
    }

    pub fn scratch_workspace(&self) -> &Path {
        &self.scratch
    }
    pub fn dependency_directory(&self) -> &Path {
        &self.deps_dir
    }
    pub fn precompiled_extern_count(&self) -> usize {
        self.externs.len()
    }

    /// Compile a candidate to metadata with direct rustc invocation. A digest
    /// cache makes exact retries return without starting another compiler.
    pub fn verify_source(&self, source: &str) -> Result<CompileOutcome, HotSwapError> {
        self.verify_source_with_edition(source, &self.edition)
    }

    pub fn verify_source_with_edition(
        &self,
        source: &str,
        edition: &str,
    ) -> Result<CompileOutcome, HotSwapError> {
        if !supported_edition(edition) {
            return Err(HotSwapError::InvalidEdition);
        }
        if source.len() > MAX_SOURCE_BYTES {
            return Err(HotSwapError::SourceTooLarge);
        }
        let started = Instant::now();
        let key = cache_key(edition, source, &self.externs);
        {
            let mut cache = self.cache.lock().map_err(|_| HotSwapError::CachePoisoned)?;
            if let Some(entry) = cache.entries.get(&key).cloned() {
                touch(&mut cache.order, key);
                return Ok(outcome(entry, true, started.elapsed()));
            }
        }

        let id = self.sequence.fetch_add(1, Ordering::Relaxed);
        let stem = format!("candidate-{}-{}-{id}", std::process::id(), self.instance_id);
        let source_path = self.scratch.join(format!("{stem}.rs"));
        let artifact_path = self.scratch.join(format!("{stem}.rmeta"));
        fs::write(&source_path, source)?;

        let mut args = vec![
            OsString::from("--edition"),
            OsString::from(edition),
            OsString::from("--crate-type=lib"),
            OsString::from("--crate-name"),
            OsString::from(format!("air_verify_{}_{}", self.instance_id, id)),
            OsString::from("--error-format=json"),
            OsString::from("--emit=metadata"),
            OsString::from("-L"),
            OsString::from(format!("dependency={}", self.deps_dir.display())),
        ];
        if let Some(sysroot) = &self.rustc_sysroot {
            args.push(OsString::from("--sysroot"));
            args.push(sysroot.as_os_str().to_owned());
        }
        for (name, path) in &self.externs {
            args.push(OsString::from("--extern"));
            args.push(OsString::from(format!("{name}={}", path.display())));
        }
        args.push(OsString::from("-o"));
        args.push(artifact_path.as_os_str().to_owned());
        args.push(source_path.as_os_str().to_owned());

        let mut sandbox = SandboxConfig::new(self.scratch.clone());
        sandbox.allow_readonly_path(self.deps_dir.clone());
        if let Some(parent) = self.rustc_program.parent() {
            sandbox.allow_readonly_path(parent.to_path_buf());
        }
        if let Some(sysroot) = &self.rustc_sysroot {
            sandbox.allow_readonly_path(sysroot.clone());
        }
        sandbox.cpu_seconds = 5;
        sandbox.address_space_bytes = 1024 * 1024 * 1024;
        sandbox.file_size_bytes = 16 * 1024 * 1024;
        sandbox.wall_timeout = Duration::from_secs(10);
        sandbox.max_output_bytes = 1024 * 1024;
        allow_rustc_read_paths(&mut sandbox);
        sandbox.allow_vfork_for_toolchain(true);
        sandbox.allow_fork_for_toolchain(true);
        let execution = run_sandboxed(&self.rustc_program, &args, &sandbox)
            .map_err(HotSwapError::SandboxLaunch)?;
        let _ = fs::remove_file(&source_path);
        let stdout = String::from_utf8_lossy(&execution.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&execution.stderr).into_owned();
        let diagnostic_stream = format!("{stdout}\n{stderr}");
        let success = execution.status.success() && !execution.timed_out;
        let output_truncated = execution.stdout_truncated || execution.stderr_truncated;
        let entry = CacheEntry {
            success,
            artifact: success.then_some(artifact_path.clone()),
            diagnostics: parse_json_diagnostics(&diagnostic_stream),
            stdout,
            stderr,
            timed_out: execution.timed_out,
            output_truncated,
            enforcement: execution.enforcement,
        };
        let result = outcome(entry.clone(), false, started.elapsed());
        self.insert_cache(key, entry)?;
        Ok(result)
    }

    /// Compile and execute a Rust test harness. The compiler receives the
    /// narrowly scoped toolchain process permissions; the generated test binary
    /// runs with a fresh strict sandbox configuration.
    pub fn verify_test_source(&self, source: &str) -> Result<TestRunOutcome, HotSwapError> {
        if source.len() > MAX_SOURCE_BYTES {
            return Err(HotSwapError::SourceTooLarge);
        }
        let id = self.sequence.fetch_add(1, Ordering::Relaxed);
        let stem = format!(
            "candidate-test-{}-{}-{id}",
            std::process::id(),
            self.instance_id
        );
        let source_path = self.exec_scratch.join(format!("{stem}.rs"));
        let binary_path = self.exec_scratch.join(stem);
        fs::write(&source_path, source)?;

        let mut args = vec![
            OsString::from("--edition"),
            OsString::from(&self.edition),
            OsString::from("--test"),
            OsString::from("--crate-name"),
            OsString::from(format!("air_test_{}_{}", self.instance_id, id)),
            OsString::from("--error-format=json"),
            OsString::from("-L"),
            OsString::from(format!("dependency={}", self.deps_dir.display())),
        ];
        if let Some(sysroot) = &self.rustc_sysroot {
            args.push(OsString::from("--sysroot"));
            args.push(sysroot.as_os_str().to_owned());
        }
        for (name, path) in &self.externs {
            args.push(OsString::from("--extern"));
            args.push(OsString::from(format!("{name}={}", path.display())));
        }
        args.push(OsString::from("-o"));
        args.push(binary_path.as_os_str().to_owned());
        args.push(source_path.as_os_str().to_owned());

        let compile_started = Instant::now();
        let mut compiler = SandboxConfig::new(self.exec_scratch.clone());
        compiler.allow_readonly_path(self.deps_dir.clone());
        if let Some(parent) = self.rustc_program.parent() {
            compiler.allow_readonly_path(parent.to_path_buf());
        }
        if let Some(sysroot) = &self.rustc_sysroot {
            compiler.allow_readonly_path(sysroot.clone());
        }
        compiler.cpu_seconds = 90;
        compiler.address_space_bytes = 4 * 1024 * 1024 * 1024;
        compiler.file_size_bytes = 128 * 1024 * 1024;
        compiler.wall_timeout = Duration::from_secs(120);
        compiler.max_output_bytes = 1024 * 1024;
        allow_rustc_read_paths(&mut compiler);
        compiler.allow_vfork_for_toolchain(true);
        compiler.allow_fork_for_toolchain(true);
        let compile = run_sandboxed(&self.rustc_program, &args, &compiler)
            .map_err(HotSwapError::SandboxLaunch)?;
        let compile_elapsed = compile_started.elapsed();
        let _ = fs::remove_file(&source_path);
        let compile_stdout = String::from_utf8_lossy(&compile.stdout).into_owned();
        let compile_stderr = String::from_utf8_lossy(&compile.stderr).into_owned();
        let diagnostic_stream = format!("{compile_stdout}\n{compile_stderr}");
        let compiled = compile.status.success() && !compile.timed_out && binary_path.is_file();
        let diagnostics = parse_json_diagnostics(&diagnostic_stream);

        if !compiled {
            let _ = fs::remove_file(&binary_path);
            return Ok(TestRunOutcome {
                compiled: false,
                passed: false,
                compile_elapsed,
                execution_elapsed: None,
                diagnostics,
                compile_stdout,
                compile_stderr,
                execution_stdout: String::new(),
                execution_stderr: String::new(),
                timed_out: compile.timed_out,
                compile_enforcement: compile.enforcement,
                execution_enforcement: None,
            });
        }

        // A fresh config keeps fork/vfork disabled for generated code.
        let mut runtime = SandboxConfig::new(self.exec_scratch.clone());
        runtime.cpu_seconds = 5;
        runtime.address_space_bytes = 1024 * 1024 * 1024;
        runtime.file_size_bytes = 16 * 1024 * 1024;
        runtime.wall_timeout = Duration::from_secs(10);
        runtime.max_output_bytes = 1024 * 1024;
        let run_started = Instant::now();
        let execution = run_sandboxed(
            &binary_path,
            &[OsString::from("--test-threads=1")],
            &runtime,
        )
        .map_err(HotSwapError::SandboxLaunch)?;
        let execution_elapsed = run_started.elapsed();
        let _ = fs::remove_file(&binary_path);
        let execution_stdout = String::from_utf8_lossy(&execution.stdout).into_owned();
        let execution_stderr = String::from_utf8_lossy(&execution.stderr).into_owned();
        Ok(TestRunOutcome {
            compiled: true,
            passed: execution.status.success() && !execution.timed_out,
            compile_elapsed,
            execution_elapsed: Some(execution_elapsed),
            diagnostics,
            compile_stdout,
            compile_stderr,
            execution_stdout,
            execution_stderr,
            timed_out: compile.timed_out || execution.timed_out,
            compile_enforcement: compile.enforcement,
            execution_enforcement: Some(execution.enforcement),
        })
    }

    fn insert_cache(&self, key: [u8; 32], entry: CacheEntry) -> Result<(), HotSwapError> {
        let mut cache = self.cache.lock().map_err(|_| HotSwapError::CachePoisoned)?;
        if let Some(old) = cache.entries.insert(key, entry) {
            if let Some(path) = old.artifact {
                let _ = fs::remove_file(path);
            }
            touch(&mut cache.order, key);
        } else {
            cache.order.push_back(key);
        }
        while cache.entries.len() > self.cache_capacity {
            let Some(evicted) = cache.order.pop_front() else {
                break;
            };
            if let Some(old) = cache.entries.remove(&evicted) {
                if let Some(path) = old.artifact {
                    let _ = fs::remove_file(path);
                }
            }
        }
        Ok(())
    }
}

fn outcome(entry: CacheEntry, cache_hit: bool, elapsed: Duration) -> CompileOutcome {
    CompileOutcome {
        success: entry.success,
        cache_hit,
        elapsed,
        artifact: entry.artifact,
        diagnostics: entry.diagnostics,
        stdout: entry.stdout,
        stderr: entry.stderr,
        timed_out: entry.timed_out,
        output_truncated: entry.output_truncated,
        enforcement: entry.enforcement,
    }
}

fn supported_edition(value: &str) -> bool {
    matches!(value, "2018" | "2021" | "2024")
}

fn cache_key(edition: &str, source: &str, externs: &[(String, PathBuf)]) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(edition.as_bytes());
    hash.update([0]);
    hash.update(source.as_bytes());
    for (name, path) in externs {
        hash.update(name.as_bytes());
        hash.update([0]);
        hash.update(path.as_os_str().to_string_lossy().as_bytes());
        hash.update([0]);
    }
    hash.finalize().into()
}

fn touch(order: &mut VecDeque<[u8; 32]>, key: [u8; 32]) {
    if let Some(index) = order.iter().position(|value| *value == key) {
        order.remove(index);
    }
    order.push_back(key);
}

#[derive(Debug, Clone)]
struct RustcToolchain {
    program: PathBuf,
    sysroot: Option<PathBuf>,
}

fn discover_rustc_toolchain() -> Result<RustcToolchain, HotSwapError> {
    let requested = std::env::var_os("RUSTC").unwrap_or_else(|| OsString::from("rustc"));
    let probe = Command::new(&requested)
        .args(["--print", "sysroot"])
        .output()
        .map_err(HotSwapError::RustcUnavailable)?;
    let sysroot = if probe.status.success() {
        String::from_utf8_lossy(&probe.stdout).trim().to_owned()
    } else {
        String::new()
    };
    if !sysroot.is_empty() {
        let sysroot = PathBuf::from(sysroot).canonicalize().ok();
        if let Some(root) = &sysroot {
            #[cfg(windows)]
            let candidate = root.join("bin").join("rustc.exe");
            #[cfg(not(windows))]
            let candidate = root.join("bin").join("rustc");
            if candidate.is_file() {
                return Ok(RustcToolchain {
                    program: candidate,
                    sysroot,
                });
            }
        }
        return Ok(RustcToolchain {
            program: resolve_executable(&requested).ok_or_else(|| {
                HotSwapError::RustcUnavailable(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    "rustc executable could not be resolved",
                ))
            })?,
            sysroot,
        });
    }
    let program = resolve_executable(&requested).ok_or_else(|| {
        HotSwapError::RustcUnavailable(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "rustc executable could not be resolved",
        ))
    })?;
    Ok(RustcToolchain {
        program,
        sysroot: None,
    })
}

fn resolve_executable(name: &OsStr) -> Option<PathBuf> {
    let requested = Path::new(name);
    if requested.components().count() > 1 || requested.is_absolute() {
        return requested.canonicalize().ok();
    }
    for directory in std::env::split_paths(&std::env::var_os("PATH")?) {
        let candidate = directory.join(requested);
        if candidate.is_file() {
            return candidate.canonicalize().ok().or(Some(candidate));
        }
    }
    None
}

fn target_deps_dir(workspace_root: &Path) -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .map(|path| {
            if path.is_absolute() {
                path
            } else {
                workspace_root.join(path)
            }
        })
        .unwrap_or_else(|| workspace_root.join("target"));
    target.join("debug").join("deps")
}

fn has_required_workspace_rlibs(deps_dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(deps_dir) else {
        return false;
    };
    let mut names = HashSet::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension() != Some(OsStr::new("rlib")) {
            continue;
        }
        if let Some(name) = crate_name(&path) {
            names.insert(name);
        }
    }
    REQUIRED_WORKSPACE_RLIBS
        .iter()
        .all(|name| names.contains(*name))
}

fn prepare_workspace_once(workspace_root: &Path, deps_dir: &Path) -> Result<(), HotSwapError> {
    let registry = PREPARED_WORKSPACES.get_or_init(|| Mutex::new(HashSet::new()));
    let mut prepared = registry.lock().map_err(|_| HotSwapError::CachePoisoned)?;
    if prepared.contains(workspace_root) && has_required_workspace_rlibs(deps_dir) {
        return Ok(());
    }
    if !has_required_workspace_rlibs(deps_dir) {
        let output = Command::new("cargo")
            .args(["build", "--offline", "--workspace", "--lib"])
            .current_dir(workspace_root)
            .output()
            .map_err(HotSwapError::CargoUnavailable)?;
        if !output.status.success() {
            return Err(HotSwapError::PreparationFailed(format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )));
        }
    }
    if !has_required_workspace_rlibs(deps_dir) {
        return Err(HotSwapError::NoPrecompiledRlibs(deps_dir.to_path_buf()));
    }
    prepared.insert(workspace_root.to_path_buf());
    Ok(())
}

fn crate_name(path: &Path) -> Option<String> {
    let stem = path.file_stem()?.to_str()?.strip_prefix("lib")?;
    let (name, hash) = stem.rsplit_once('-')?;
    if hash.len() < 8 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let normalized = name.replace('-', "_");
    (!normalized.is_empty()
        && normalized
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_'))
    .then_some(normalized)
}

fn discover_rlibs(deps_dir: &Path) -> Result<Vec<(String, PathBuf)>, HotSwapError> {
    let entries = fs::read_dir(deps_dir).map_err(HotSwapError::Io)?;
    let mut paths = entries
        .filter_map(std::result::Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension() == Some(OsStr::new("rlib")))
        .collect::<Vec<_>>();
    paths.sort();
    let mut libraries = BTreeMap::new();
    for path in paths {
        if let Some(name) = crate_name(&path) {
            libraries.entry(name).or_insert(path);
        }
    }
    if libraries.is_empty() {
        return Err(HotSwapError::NoPrecompiledRlibs(deps_dir.to_path_buf()));
    }
    Ok(libraries.into_iter().collect())
}

fn select_scratch_workspace() -> Result<PathBuf, HotSwapError> {
    let override_path = std::env::var_os("AIR_VERIFY_ROOT").map(PathBuf::from);
    let candidates = override_path.into_iter().chain([
        PathBuf::from("/dev/shm/air-verify"),
        PathBuf::from("/tmp/air-verify"),
        std::env::temp_dir().join("air-verify"),
    ]);
    let mut last_error = None;
    for path in candidates {
        match fs::create_dir_all(&path) {
            Ok(()) => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    if let Err(error) =
                        fs::set_permissions(&path, fs::Permissions::from_mode(0o700))
                    {
                        last_error = Some(error);
                        continue;
                    }
                }
                return path.canonicalize().map_err(HotSwapError::Io);
            }
            Err(error) => last_error = Some(error),
        }
    }
    Err(HotSwapError::Io(last_error.unwrap_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "no scratch workspace candidate",
        )
    })))
}

/// Select a private scratch directory on an executable filesystem. /dev/shm
/// remains the preferred location for metadata; linked test binaries need exec.
fn select_exec_scratch_workspace() -> Result<PathBuf, HotSwapError> {
    let override_path = std::env::var_os("AIR_VERIFY_EXEC_ROOT").map(PathBuf::from);
    let candidates = override_path.into_iter().chain([
        PathBuf::from("/tmp/air-verify-exec"),
        std::env::temp_dir().join("air-verify-exec"),
    ]);
    let mut last_error = None;
    for path in candidates {
        match fs::create_dir_all(&path) {
            Ok(()) => {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    if let Err(error) =
                        fs::set_permissions(&path, fs::Permissions::from_mode(0o700))
                    {
                        last_error = Some(error);
                        continue;
                    }
                }
                let canonical = match path.canonicalize() {
                    Ok(path) => path,
                    Err(error) => {
                        last_error = Some(error);
                        continue;
                    }
                };
                if exec_probe_succeeds(&canonical) {
                    return Ok(canonical);
                }
                last_error = Some(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    format!("filesystem is not executable: {}", canonical.display()),
                ));
            }
            Err(error) => last_error = Some(error),
        }
    }
    Err(HotSwapError::Io(last_error.unwrap_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "no executable scratch workspace candidate",
        )
    })))
}

#[cfg(unix)]
fn exec_probe_succeeds(directory: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let id = NEXT_VERIFIER_ID.fetch_add(1, Ordering::Relaxed);
    let probe = directory.join(format!(".air-exec-probe-{}-{id}", std::process::id()));
    if fs::write(&probe, "#!/bin/sh\nexit 0\n").is_err() {
        return false;
    }
    if fs::set_permissions(&probe, fs::Permissions::from_mode(0o700)).is_err() {
        let _ = fs::remove_file(&probe);
        return false;
    }
    let executable = Command::new(&probe)
        .status()
        .is_ok_and(|status| status.success());
    let _ = fs::remove_file(&probe);
    executable
}

#[cfg(not(unix))]
fn exec_probe_succeeds(_directory: &Path) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sandbox::Enforcement;

    fn artifact_dir_for_test() -> PathBuf {
        static TEST_DEPS: OnceLock<PathBuf> = OnceLock::new();
        TEST_DEPS
            .get_or_init(|| {
                static NEXT: AtomicU64 = AtomicU64::new(0);
                let id = NEXT.fetch_add(1, Ordering::Relaxed);
                let dir = std::env::temp_dir()
                    .join(format!("air-verify-test-rlibs-{}-{id}", std::process::id()));
                fs::create_dir_all(&dir).unwrap();
                let source = dir.join("dependency.rs");
                let library = dir.join("libhot_swap_test_dep-0123456789abcdef.rlib");
                fs::write(&source, "pub fn answer() -> u8 { 42 }").unwrap();
                let output = Command::new("rustc")
                    .args([
                        "--edition=2021",
                        "--crate-type=rlib",
                        "--crate-name=hot_swap_test_dep",
                    ])
                    .arg("--emit=link")
                    .arg("-o")
                    .arg(&library)
                    .arg(&source)
                    .output()
                    .expect("start rustc for an isolated test rlib");
                let _ = fs::remove_file(source);
                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
                dir
            })
            .clone()
    }

    fn verifier() -> WarmRustVerifier {
        let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        WarmRustVerifier::from_prebuilt_artifacts(
            workspace_root,
            artifact_dir_for_test(),
            DEFAULT_EDITION,
            8,
        )
        .expect("use Cargo's already built dependency artifacts")
    }

    #[test]
    fn rustc_sandbox_launch_matrix() {
        let verifier = verifier();
        let requested = std::env::var_os("RUSTC").unwrap_or_else(|| OsString::from("rustc"));
        let baseline_root = std::env::temp_dir().join(format!(
            "air-rootless-sandbox-{}-hotswap-matrix",
            std::process::id()
        ));
        let baseline_scratch = baseline_root.join("scratch");
        let _ = fs::remove_dir_all(&baseline_root);
        fs::create_dir_all(&baseline_scratch).unwrap();

        let env_snapshot = [
            "RUSTC",
            "PATH",
            "HOME",
            "CARGO_HOME",
            "RUSTUP_HOME",
            "LD_LIBRARY_PATH",
            "RUSTFLAGS",
            "CARGO_ENCODED_RUSTFLAGS",
            "TMPDIR",
        ]
        .map(|key| format!("{key}={:?}", std::env::var_os(key)));
        println!(
            "HOT_SWAP_MATRIX env={:?} resolved_rustc={:?} sysroot={:?} deps={:?}",
            env_snapshot, verifier.rustc_program, verifier.rustc_sysroot, verifier.deps_dir
        );

        let make_config = |scratch: &Path, address_space: u64, file_size: u64, full_paths: bool| {
            let mut config = SandboxConfig::new(scratch);
            config.cpu_seconds = 90;
            config.address_space_bytes = address_space;
            config.file_size_bytes = file_size;
            config.wall_timeout = Duration::from_secs(120);
            config.max_output_bytes = 1024 * 1024;
            allow_rustc_read_paths(&mut config);
            if full_paths {
                config.allow_readonly_path(verifier.deps_dir.clone());
                if let Some(parent) = verifier.rustc_program.parent() {
                    config.allow_readonly_path(parent.to_path_buf());
                }
                if let Some(sysroot) = &verifier.rustc_sysroot {
                    config.allow_readonly_path(sysroot.clone());
                }
            }
            config.allow_vfork_for_toolchain(true);
            config.allow_fork_for_toolchain(true);
            config
        };
        let log_run = |label: &str, program: &OsStr, args: &[OsString], config: &SandboxConfig| {
            match run_sandboxed(program, args, config) {
                Ok(output) => {
                    println!("HOT_SWAP_MATRIX label={} program={:?} args={:?} status={:?} stdout={:?} stderr={:?} enforcement={:?}",
                        label, program, args, output.status, output.stdout, output.stderr, output.enforcement);
                    output.status.success()
                }
                Err(error) => {
                    println!(
                        "HOT_SWAP_MATRIX label={} program={:?} args={:?} spawn_error={:?}",
                        label, program, args, error
                    );
                    false
                }
            }
        };

        let baseline_high = make_config(
            &baseline_scratch,
            4 * 1024 * 1024 * 1024,
            128 * 1024 * 1024,
            false,
        );
        let baseline_low = make_config(
            &baseline_scratch,
            1024 * 1024 * 1024,
            16 * 1024 * 1024,
            false,
        );
        let current_high = make_config(
            &verifier.exec_scratch,
            4 * 1024 * 1024 * 1024,
            128 * 1024 * 1024,
            true,
        );
        let current_low = make_config(
            &verifier.scratch,
            1024 * 1024 * 1024,
            16 * 1024 * 1024,
            true,
        );
        let baseline_full_high = make_config(
            &baseline_scratch,
            4 * 1024 * 1024 * 1024,
            128 * 1024 * 1024,
            true,
        );
        println!(
            "HOT_SWAP_MATRIX scratch baseline={:?} current_exec={:?} current_meta={:?}",
            baseline_scratch.canonicalize(),
            verifier.exec_scratch.canonicalize(),
            verifier.scratch.canonicalize()
        );

        let version = [OsString::from("--version")];
        let cc = resolve_executable(OsStr::new("cc")).unwrap_or_else(|| PathBuf::from("cc"));
        let baseline_version_ok = log_run(
            "baseline_requested_version_4g128",
            &requested,
            &version,
            &baseline_high,
        );
        let baseline_resolved_ok = log_run(
            "baseline_resolved_version_4g128",
            verifier.rustc_program.as_os_str(),
            &version,
            &baseline_high,
        );
        let current_requested_ok = log_run(
            "current_requested_version_4g128",
            &requested,
            &version,
            &current_high,
        );
        let current_resolved_ok = log_run(
            "current_resolved_version_4g128",
            verifier.rustc_program.as_os_str(),
            &version,
            &current_high,
        );
        let baseline_cc_ok = log_run(
            "baseline_cc_version",
            cc.as_os_str(),
            &version,
            &baseline_high,
        );
        for (label, path) in [
            ("deps_dir", verifier.deps_dir.as_path()),
            ("rustc_program_file", verifier.rustc_program.as_path()),
            ("rustc_parent_dir", verifier.rustc_program.parent().unwrap()),
            (
                "sysroot_dir",
                verifier.rustc_sysroot.as_ref().unwrap().as_path(),
            ),
        ] {
            let mut one_path = make_config(
                &baseline_scratch,
                4 * 1024 * 1024 * 1024,
                128 * 1024 * 1024,
                false,
            );
            one_path.allow_readonly_path(path.to_path_buf());
            let label = format!("one_readonly_path_{label}");
            let _ = log_run(
                &label,
                verifier.rustc_program.as_os_str(),
                &version,
                &one_path,
            );
        }
        let _ = log_run(
            "current_resolved_version_1g16",
            verifier.rustc_program.as_os_str(),
            &version,
            &current_low,
        );

        let metadata_path = baseline_scratch.join("matrix-meta.rmeta");
        let metadata_source = baseline_scratch.join("matrix-meta.rs");
        fs::write(&metadata_source, "pub fn matrix_answer() -> u8 { 42 }").unwrap();
        let mut progressive = vec![
            OsString::from("--edition=2021"),
            OsString::from("--crate-type=lib"),
            OsString::from("--crate-name"),
            OsString::from("air_matrix_meta"),
            OsString::from("--emit=metadata"),
            OsString::from("-o"),
            metadata_path.as_os_str().to_owned(),
            metadata_source.as_os_str().to_owned(),
        ];
        let _ = log_run(
            "metadata_minimal_requested_4g128",
            &requested,
            &progressive,
            &baseline_high,
        );
        progressive.push(OsString::from("--error-format=json"));
        let _ = log_run(
            "metadata_plus_error_format_requested_4g128",
            &requested,
            &progressive,
            &baseline_high,
        );
        progressive.push(OsString::from("-L"));
        progressive.push(OsString::from(format!(
            "dependency={}",
            verifier.deps_dir.display()
        )));
        let _ = log_run(
            "metadata_plus_L_requested_4g128",
            &requested,
            &progressive,
            &baseline_high,
        );
        if let Some(sysroot) = &verifier.rustc_sysroot {
            progressive.push(OsString::from("--sysroot"));
            progressive.push(sysroot.as_os_str().to_owned());
        }
        let _ = log_run(
            "metadata_plus_sysroot_requested_4g128",
            &requested,
            &progressive,
            &baseline_high,
        );
        for (name, path) in &verifier.externs {
            progressive.push(OsString::from("--extern"));
            progressive.push(OsString::from(format!("{name}={}", path.display())));
            let label = format!("metadata_plus_extern_{name}_requested_4g128");
            if !log_run(&label, &requested, &progressive, &baseline_high) {
                break;
            }
        }

        let mut exact_metadata = vec![
            OsString::from("--edition"),
            OsString::from(&verifier.edition),
            OsString::from("--crate-type=lib"),
            OsString::from("--crate-name"),
            OsString::from("air_verify_matrix"),
            OsString::from("--error-format=json"),
            OsString::from("--emit=metadata"),
            OsString::from("-L"),
            OsString::from(format!("dependency={}", verifier.deps_dir.display())),
        ];
        if let Some(sysroot) = &verifier.rustc_sysroot {
            exact_metadata.push(OsString::from("--sysroot"));
            exact_metadata.push(sysroot.as_os_str().to_owned());
        }
        for (name, path) in &verifier.externs {
            exact_metadata.push(OsString::from("--extern"));
            exact_metadata.push(OsString::from(format!("{name}={}", path.display())));
        }
        exact_metadata.push(OsString::from("-o"));
        exact_metadata.push(baseline_scratch.join("exact-meta.rmeta").into_os_string());
        exact_metadata.push(metadata_source.as_os_str().to_owned());
        let _ = log_run(
            "exact_metadata_resolved_4g128_baseline_paths_only",
            verifier.rustc_program.as_os_str(),
            &exact_metadata,
            &baseline_high,
        );
        let _ = log_run(
            "exact_metadata_resolved_4g128_fullpaths",
            verifier.rustc_program.as_os_str(),
            &exact_metadata,
            &baseline_full_high,
        );
        let _ = log_run(
            "exact_metadata_resolved_4g128_current_fullpaths",
            verifier.rustc_program.as_os_str(),
            &exact_metadata,
            &current_high,
        );
        let _ = log_run(
            "exact_metadata_resolved_1g16",
            verifier.rustc_program.as_os_str(),
            &exact_metadata,
            &baseline_low,
        );
        let _ = log_run(
            "exact_metadata_resolved_current_1g16",
            verifier.rustc_program.as_os_str(),
            &exact_metadata,
            &current_low,
        );
        let actual_source = baseline_scratch.join("actual-meta.rs");
        fs::write(
            &actual_source,
            "pub fn answer() -> u8 { hot_swap_test_dep::answer() }",
        )
        .unwrap();
        let mut actual_metadata = exact_metadata.clone();
        actual_metadata.pop();
        actual_metadata.push(actual_source.as_os_str().to_owned());
        let _ = log_run(
            "actual_candidate_resolved_4g128",
            verifier.rustc_program.as_os_str(),
            &actual_metadata,
            &baseline_full_high,
        );
        let _ = log_run(
            "actual_candidate_resolved_1g16",
            verifier.rustc_program.as_os_str(),
            &actual_metadata,
            &current_low,
        );

        let test_source = baseline_scratch.join("matrix-test.rs");
        fs::write(
            &test_source,
            "#[test] fn matrix_test() { assert_eq!(2 + 2, 4); }",
        )
        .unwrap();
        let test_binary = baseline_scratch.join("matrix-test");
        let test_args = [
            OsString::from("--edition"),
            OsString::from(&verifier.edition),
            OsString::from("--test"),
            OsString::from("--crate-name"),
            OsString::from("air_test_matrix"),
            OsString::from("--error-format=json"),
            OsString::from("-L"),
            OsString::from(format!("dependency={}", verifier.deps_dir.display())),
            OsString::from("--sysroot"),
            verifier
                .rustc_sysroot
                .as_ref()
                .unwrap()
                .as_os_str()
                .to_owned(),
            OsString::from("-o"),
            test_binary.into_os_string(),
            test_source.clone().into_os_string(),
        ];
        let _ = log_run(
            "test_harness_resolved_4g128",
            verifier.rustc_program.as_os_str(),
            &test_args,
            &baseline_high,
        );
        let _ = log_run(
            "test_harness_resolved_4g128_fullpaths",
            verifier.rustc_program.as_os_str(),
            &test_args,
            &current_high,
        );
        let test_minimal_args = [
            OsString::from("--edition=2021"),
            OsString::from("--test"),
            OsString::from("--crate-name"),
            OsString::from("air_test_matrix_minimal"),
            test_source.clone().into_os_string(),
            OsString::from("-o"),
            baseline_scratch.join("test-minimal").into_os_string(),
        ];
        let _ = log_run(
            "test_harness_minimal_requested_4g128",
            &requested,
            &test_minimal_args,
            &baseline_high,
        );

        let _ = fs::remove_dir_all(&baseline_root);
        assert!(baseline_version_ok);
        assert!(baseline_resolved_ok);
        assert!(current_requested_ok);
        assert!(current_resolved_ok);
        assert!(baseline_cc_ok);
    }

    #[test]
    fn generated_test_harness_runs_with_strict_sandbox() {
        let verifier = verifier();
        let result = verifier
            .verify_test_source("#[test] fn answer_is_correct() { assert_eq!(40 + 2, 42); }")
            .unwrap();
        println!("HOT_SWAP_DEBUG_TEST compiled={} passed={} timed_out={} compile_stdout={:?} compile_stderr={:?} run_stdout={:?} run_stderr={:?}",
            result.compiled, result.passed, result.timed_out, result.compile_stdout, result.compile_stderr,
            result.execution_stdout, result.execution_stderr);
        assert!(result.compiled);
        assert!(result.passed);
        assert_eq!(result.compile_enforcement.seccomp, Enforcement::Enforced);
        assert_eq!(
            result.execution_enforcement.unwrap().seccomp,
            Enforcement::Enforced
        );
        assert!(result.execution_stdout.contains("1 passed"));
        println!(
            "HOT_SWAP_TEST compiled=true passed=true compile_ms={} run_ms={}",
            result.compile_elapsed.as_secs_f64() * 1000.0,
            result.execution_elapsed.unwrap().as_secs_f64() * 1000.0,
        );
    }

    #[test]
    fn generated_test_harness_failure_is_reported() {
        let verifier = verifier();
        let result = verifier
            .verify_test_source("#[test] fn intentionally_fails() { assert_eq!(1, 2); }")
            .unwrap();
        println!("HOT_SWAP_DEBUG_FAILTEST compiled={} passed={} compile_stderr={:?} run_stdout={:?} run_stderr={:?}",
            result.compiled, result.passed, result.compile_stderr, result.execution_stdout, result.execution_stderr);
        assert!(result.compiled);
        assert!(!result.passed);
        assert!(result.execution_stdout.contains("1 failed"));
        assert_eq!(
            result.execution_enforcement.unwrap().seccomp,
            Enforcement::Enforced
        );
    }

    #[test]
    fn executable_scratch_probe_selects_exec_capable_filesystem() {
        let path = select_exec_scratch_workspace().unwrap();
        assert!(path.is_absolute());
        assert!(exec_probe_succeeds(&path));
    }

    #[test]
    fn direct_rustc_compile_and_exact_retry_cache() {
        let verifier = verifier();
        let source = "pub fn answer() -> u8 { hot_swap_test_dep::answer() }";
        let first = verifier.verify_source(source).unwrap();
        println!("HOT_SWAP_DEBUG_METADATA success={} timed_out={} truncated={} stdout={:?} stderr={:?} diagnostics={:?}",
            first.success, first.timed_out, first.output_truncated, first.stdout, first.stderr, first.diagnostics);
        assert!(first.success);
        assert!(!first.cache_hit);
        assert!(!first.timed_out);
        assert!(!first.output_truncated);
        assert_eq!(first.enforcement.resource_limits, Enforcement::Enforced);
        assert_eq!(first.enforcement.seccomp, Enforcement::Enforced);
        assert!(matches!(
            first.enforcement.landlock,
            Enforcement::Enforced | Enforcement::Unavailable
        ));
        assert!(first.artifact.as_ref().is_some_and(|path| path.exists()));
        let second = verifier.verify_source(source).unwrap();
        assert!(second.success);
        assert!(second.cache_hit);
        assert!(second.elapsed <= first.elapsed || second.elapsed.as_millis() == 0);
        println!(
            "HOT_SWAP_RUSTC success=true first_ms={} cached_ms={} cached=true",
            first.elapsed.as_secs_f64() * 1000.0,
            second.elapsed.as_secs_f64() * 1000.0,
        );
    }

    #[test]
    fn structured_rustc_failure_is_returned() {
        let verifier = verifier();
        let result = verifier
            .verify_source("pub fn broken() { let _: u32 = \"x\"; }")
            .unwrap();
        println!(
            "HOT_SWAP_DEBUG_DIAGNOSTIC success={} stdout={:?} stderr={:?} diagnostics={:?}",
            result.success, result.stdout, result.stderr, result.diagnostics
        );
        assert!(!result.success);
        assert!(
            result.diagnostics.iter().any(|diagnostic| {
                diagnostic.code.as_deref() == Some("E0308")
                    && diagnostic.primary_span().is_some()
                    && !diagnostic.message.is_empty()
            }),
            "diagnostics: {:?}",
            result.diagnostics
        );
        assert!(result.stderr.contains("error"));
    }

    #[test]
    fn enforces_source_and_edition_bounds() {
        let verifier = verifier();
        assert!(matches!(
            verifier.verify_source_with_edition("fn x() {}", "1998"),
            Err(HotSwapError::InvalidEdition)
        ));
        assert!(matches!(
            verifier.verify_source(&"x".repeat(MAX_SOURCE_BYTES + 1)),
            Err(HotSwapError::SourceTooLarge)
        ));
    }

    #[test]
    fn scratch_workspace_is_private_and_memory_first() {
        let verifier = verifier();
        assert!(verifier.scratch_workspace().is_absolute());
        assert!(verifier.scratch_workspace().exists());
        assert!(verifier.dependency_directory().exists());
        assert!(verifier.precompiled_extern_count() > 0);
    }
}
