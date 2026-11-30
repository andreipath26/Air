#![allow(clippy::possible_missing_else)]
mod coding_cli;
use air_core::store::{parse_tsv, Fact, Store};
use std::{
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, BufWriter, Read, Write},
    path::Path,
};
fn show(f: &Fact) {
    println!(
        "{} | {} | {} | sources: {:?}",
        f.subject, f.relation, f.object, f.sources
    );
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str){
 Some("coding") => coding_cli::run(&a[2..])?,
 Some("--help"|"-h") => println!("AIR experimental runtime\n  air-cli coding --help\n  air-cli doctor\nRun without arguments for the legacy research command list."),
 Some("review-batch") if a.len()==4=>{#[derive(serde::Deserialize)]#[serde(deny_unknown_fields)]struct Row{subject:String,relation:String,object:String,reviewer:String,rationale:String}let mut raw=vec![];File::open(&a[3])?.take(8388609).read_to_end(&mut raw)?;if raw.len()>8388608{return Err("review file limit".into())}let rows:Vec<Row>=serde_json::from_slice(&raw)?;if rows.is_empty()||rows.len()>10000{return Err("review batch limit".into())}let p=air_core::policy::Policy::open(Path::new(&a[2]))?;for r in rows{p.review(&r.subject,&r.relation,&r.object,&air_core::policy::Review{verdict:air_core::policy::Verdict::Accepted,reviewer:r.reviewer,rationale:r.rationale})?;} }
 #[cfg(feature = "track-b")]
 Some("factual-serve") if a.len()==5=>{use air_core::{factual::{Router,Spec},indexed::{Indexed,Limits},policy::Policy};let mut raw=vec![];File::open(&a[4])?.take(4194305).read_to_end(&mut raw)?;if raw.len()>4194304{return Err("router spec limit".into())}let router=Router::new(serde_json::from_slice::<Spec>(&raw)?)?;let db=Indexed::open(Path::new(&a[2]),Limits::default())?;let policy=Policy::open(Path::new(&a[3]))?;let stdin=io::stdin();let mut input=stdin.lock();let stdout=io::stdout();let mut output=stdout.lock();loop{let mut line=String::new();let n=Read::take(&mut input,16385).read_line(&mut line)?;if n==0{break}if n>16384{return Err("request limit".into())}let q:String=serde_json::from_str(&line)?;serde_json::to_writer(&mut output,&router.ask(&db,&policy,&q)?)?;output.write_all(b"\n")?;output.flush()?;}}
 #[cfg(feature = "track-b")]
 Some("amt-discover") if a.len()==4=>{let mut raw=vec![];File::open(&a[2])?.take(1048577).read_to_end(&mut raw)?;if raw.len()>1048576{return Err("spec limit".into())}let spec:air_core::discovery::Spec=serde_json::from_slice(&raw)?;let model=air_core::model::LocalModel::new(std::env::var("AIR_MODEL_PORT")?.parse()?,&std::env::var("AIR_MODEL_NAME").unwrap_or_else(|_|"local".into()))?;let r=air_core::discovery::interrogate(&model,&spec,&raw)?;let out=OpenOptions::new().create_new(true).write(true).open(&a[3])?;serde_json::to_writer_pretty(out,&r)?;}
 #[cfg(feature = "track-b")]
 Some("classifier-package") if a.len()==5=>{let mut raw=vec![];File::open(&a[2])?.take(1048577).read_to_end(&mut raw)?;let p=air_core::classifier_package::build(&raw,&a[3])?;let out=OpenOptions::new().create_new(true).write(true).open(&a[4])?;serde_json::to_writer_pretty(out,&p)?;}
 #[cfg(feature = "track-b")]
 Some("classifier-run") if a.len()==4=>{let p=air_core::classifier_package::load(Path::new(&a[2]))?;println!("{}",serde_json::to_string(&p.classifier()?.classify(&a[3])?)?);}
 #[cfg(feature = "track-b")]
 Some("classifier-install") if a.len()==5=>{let mut raw=vec![];File::open(&a[3])?.take(1048577).read_to_end(&mut raw)?;if raw.len()>1048576||air_core::consolidation::digest(&raw)!=a[4]{return Err("package integrity".into())}let p:air_core::classifier_package::Package=serde_json::from_slice(&raw)?;let mut t=air_core::learned_router::Training::open(Path::new(&a[2]))?;println!("Installed {} routing examples by operator request; suggestions only",t.install(&p)?);}
 #[cfg(feature = "track-b")]
 Some("select-representation") if a.len()==4=>{let mut x=String::new();File::open(&a[2])?.take(65537).read_to_string(&mut x)?;if x.len()>65536{return Err("candidate limit".into())}let mut y=String::new();File::open(&a[3])?.take(4097).read_to_string(&mut y)?;if y.len()>4096{return Err("criteria limit".into())}let candidates:Vec<air_core::representation_selection::Candidate>=serde_json::from_str(&x)?;let criteria=serde_json::from_str(&y)?;println!("{}",serde_json::to_string(&air_core::representation_selection::choose(&candidates,&criteria)?)?);}
 #[cfg(feature = "track-b")]
 Some("amt-stats") if a.len()==3=>{let p=Path::new(&a[2]);let i=air_core::checkpoint::inspect(p)?;println!("{}",serde_json::to_string_pretty(&air_core::checkpoint::statistics(p,&i)?)?);}
 #[cfg(feature = "track-b")]
 Some("amt-facts"|"amt-classify") if (a[1]=="amt-facts"&&a.len()==5)||(a[1]=="amt-classify"&&a.len()==4)=>{let mut raw=vec![];File::open(&a[2])?.take(1048577).read_to_end(&mut raw)?;if raw.len()>1048576{return Err("spec limit".into())}let model=air_core::model::LocalModel::new(std::env::var("AIR_MODEL_PORT")?.parse()?,&std::env::var("AIR_MODEL_NAME").unwrap_or_else(|_|"local".into()))?;let v=if a[1]=="amt-facts"{let s:air_core::amt_knowledge::Spec=serde_json::from_slice(&raw)?;let path=Path::new(&a[4]);let _=OpenOptions::new().create_new(true).write(true).open(path)?;let mut d=air_core::indexed::Indexed::create(path,air_core::indexed::Limits::default())?;serde_json::to_value(air_core::amt_knowledge::convert(&model,&s,&raw,&mut d)?)?}else{let s:air_core::amt_classification::Spec=serde_json::from_slice(&raw)?;serde_json::to_value(air_core::amt_classification::convert(&model,&s,&raw)?)?};let out=OpenOptions::new().write(true).create_new(true).open(&a[3])?;serde_json::to_writer_pretty(out,&v)?;}
 #[cfg(feature = "track-b")]
 Some("amt-inspect") if a.len()==3=>{println!("{}",serde_json::to_string_pretty(&air_core::checkpoint::inspect(Path::new(&a[2]))?)?);}
 #[cfg(feature = "track-b")]
 Some("amt-convert") if a.len()==4=>{let mut raw=vec![];File::open(&a[2])?.take(1048577).read_to_end(&mut raw)?;if raw.len()>1048576{return Err("spec limit".into())}let spec:air_core::amt::Spec=serde_json::from_slice(&raw)?;let model=air_core::model::LocalModel::new(std::env::var("AIR_MODEL_PORT")?.parse()?,&std::env::var("AIR_MODEL_NAME").unwrap_or_else(|_|"local".into()))?;let report=air_core::amt::convert(&model,&spec,&raw)?;let mut out=OpenOptions::new().write(true).create_new(true).open(&a[3])?;serde_json::to_writer_pretty(&mut out,&report)?;println!("Pilot passed: {}; candidate remains unapproved",report.pilot_passed);}
 #[cfg(feature = "track-b")]
 Some("amt-import") if a.len()==4=>{let mut raw=vec![];File::open(&a[2])?.take(1048577).read_to_end(&mut raw)?;if raw.len()>1048576{return Err("report limit".into())}let v:serde_json::Value=serde_json::from_slice(&raw)?;if v["pilot_passed"]!=true{return Err("pilot not passed".into())}let skill:air_core::skills::Skill=serde_json::from_value(v.get("candidate").ok_or("candidate absent")?.clone())?;let mut m=air_core::cognition::Memory::open(Path::new(&a[3]))?;println!("Unapproved candidate version {}",m.publish_skill(&skill)?);}
 #[cfg(feature = "track-b")]
 Some("teach-route") if a.len()==5=>{air_core::learned_router::Training::open(Path::new(&a[2]))?.teach(&a[3],&a[4])?;}
 #[cfg(feature = "track-b")]
 Some("observe") if a.len()==5=>{air_core::prediction::Predictor::open(Path::new(&a[2]))?.observe(&a[3],&a[4])?;}
 #[cfg(feature = "track-b")]
 Some("predict") if a.len()==4=>{for (s,n) in air_core::prediction::Predictor::open(Path::new(&a[2]))?.predict(&a[3],8)?{println!("{n} | {s}");}}
 #[cfg(feature = "track-b")]
 Some("revision-put") if a.len()==5=>{let mut r=air_core::revision::Revisions::open(Path::new(&a[2]))?;let mut b=vec![];File::open(&a[4])?.take(262145).read_to_end(&mut b)?;println!("{}",r.commit(&a[3],&b)?);}
 #[cfg(feature = "track-b")]
 Some("revision-get") if a.len()==4=>{let r=air_core::revision::Revisions::open(Path::new(&a[2]))?;io::stdout().write_all(&r.read(&a[3],None)?.ok_or("revision not found")?)?;}
 #[cfg(feature = "track-b")]
 Some("revision-rollback") if a.len()==5=>{let mut r=air_core::revision::Revisions::open(Path::new(&a[2]))?;println!("{}",r.rollback(&a[3],a[4].parse()?)?);}
 #[cfg(feature = "track-b")]
 Some("compact-put") if a.len()==5=>{let c=air_core::compact::Compact::open(Path::new(&a[2]))?;let mut b=vec![];File::open(&a[4])?.take(262145).read_to_end(&mut b)?;println!("compressed bytes: {}",c.put(&a[3],&b)?);}
 #[cfg(feature = "track-b")]
 Some("compact-get") if a.len()==4=>{let c=air_core::compact::Compact::open(Path::new(&a[2]))?;io::stdout().write_all(&c.get(&a[3])?.ok_or("block not found")?)?;}
 #[cfg(feature = "track-b")]
 Some("temporal-record") if a.len()==9=>{let t=air_core::temporal::Timeline::open(Path::new(&a[2]))?;let until=if a[7]=="none"{None}else{Some(a[7].parse()?)};println!("{}",t.record(&a[3],&a[4],&a[5],a[6].parse()?,until,&a[8])?);}
 #[cfg(feature = "track-b")]
 Some("temporal-at") if a.len()==6=>{let t=air_core::temporal::Timeline::open(Path::new(&a[2]))?;let (v,truncated)=t.at(&a[3],&a[4],a[5].parse()?)?;println!("Unverified temporal claims; truncated={truncated}");for x in v{println!("{:?}",x);}}
 #[cfg(feature = "track-b")]
 Some("package-import") if a.len()==6=>{use air_core::{indexed::{Indexed,Limits},policy::Policy,packages::{Manifest,import}};let mut raw=String::new();File::open(&a[4])?.take(4097).read_to_string(&mut raw)?;if raw.len()>4096{return Err("manifest limit".into())}let m:Manifest=serde_json::from_str(&raw)?;let p=Policy::open(Path::new(&a[3]))?;let mut d=Indexed::create(Path::new(&a[2]),Limits::default())?;let (i,j)=import(&mut d,&p,&m,Path::new(&a[5]))?;println!("Inserted {i}, merged {j}; package integrity checked, claims unverified");}
 #[cfg(feature = "track-b")]
 Some("probability") if a.len()==3=>{let mut raw=String::new();File::open(&a[2])?.take(32769).read_to_string(&mut raw)?;if raw.len()>32768{return Err("model limit".into())}let h:Vec<air_core::probability::Hypothesis>=serde_json::from_str(&raw)?;println!("{}",serde_json::to_string(&air_core::probability::infer(&h)?)?);}
 #[cfg(feature = "track-b")]
 Some("session"|"plan"|"evaluate"|"dataflow"|"serve") if (a[1]=="serve"&&a.len()==5)||(a[1]!="serve"&&a.len()==6)=>{use air_core::{indexed::{Indexed,Limits},cognition::Memory,policy::Policy,engine::Engine,language::Language,model::LocalModel};let d=Indexed::open(Path::new(&a[2]),Limits::default())?;let m=Memory::open(Path::new(&a[3]))?;let p=Policy::open(Path::new(&a[4]))?;let model=match std::env::var("AIR_MODEL_PORT"){Ok(port)=>Some(LocalModel::new(port.parse()?,&std::env::var("AIR_MODEL_NAME").unwrap_or_else(|_|"local".into()))?),Err(_)=>None};let lang=match std::env::var("AIR_LANGUAGE").as_deref(){Ok("fr")=>Language::French,Ok("ro")=>Language::Romanian,_=>Language::English};let e=Engine{knowledge:&d,memory:&m,policy:&p,model:model.as_ref().map(|x|x as &dyn air_core::router::SemanticRouter),language:lang};if a[1]=="serve"{air_core::runtime::serve(&e,io::stdin().lock(),io::stdout().lock())?;}else if a[1]=="session"{let r=e.ask(&a[5])?;println!("{}",r.text);eprintln!("path={} model_called={} complete={}",r.path,r.model_called,r.complete);}else{let mut raw=String::new();File::open(&a[5])?.take(1048577).read_to_string(&mut raw)?;if raw.len()>1048576{return Err("input limit".into())}if a[1]=="dataflow"{let p:air_core::dataflow::Program=serde_json::from_str(&raw)?;println!("{}",serde_json::to_string(&air_core::dataflow::execute(&e,&p)?)?);}else if a[1]=="plan"{let p:air_core::plan::Plan=serde_json::from_str(&raw)?;println!("{}",serde_json::to_string(&air_core::plan::execute(&e,&p)?)?);}else{let cases:Vec<air_core::evaluation::Case>=serde_json::from_str(&raw)?;println!("{}",serde_json::to_string(&air_core::evaluation::run(&e,&cases)?)?);}}}
 Some("alias") if a.len()==6=>{air_core::policy::Policy::open(Path::new(&a[2]))?.alias(&a[3],&a[4],&a[5])?;}
 Some("review") if a.len()==9=>{use air_core::policy::{Policy,Review,Verdict};let verdict=match a[6].as_str(){"accept"=>Verdict::Accepted,"reject"=>Verdict::Rejected,"reset"=>Verdict::Unreviewed,_=>return Err("invalid verdict".into())};println!("{}",Policy::open(Path::new(&a[2]))?.review(&a[3],&a[4],&a[5],&Review{verdict,reviewer:a[7].clone(),rationale:a[8].clone()})?);}
 Some("revoke-skill") if a.len()==5=>{air_core::policy::Policy::open(Path::new(&a[2]))?.revoke_skill(&a[3],a[4].parse()?)?;}
 #[cfg(feature = "track-b")]
 Some("amt-package") if a.len()==5=>{let mut raw=vec![];File::open(&a[2])?.take(1048577).read_to_end(&mut raw)?;let p=air_core::intelligence_package::build(&raw,&a[3])?;let mut f=OpenOptions::new().create_new(true).write(true).open(&a[4])?;serde_json::to_writer_pretty(&mut f,&p)?;}
 #[cfg(feature = "track-b")]
 Some("amt-package-run") if a.len()>=4&&a.len()<=12=>{let p=air_core::intelligence_package::load(Path::new(&a[2]))?;let args=a[3..].iter().map(|s|s.parse::<i64>()).collect::<Result<Vec<_>,_>>()?;println!("{}",p.run(&args)?);}
 #[cfg(feature = "track-b")]
 Some("approve-skill") if a.len()==6=>{let m=air_core::cognition::Memory::open(Path::new(&a[3]))?;let v:i64=a[5].parse()?;let skill=m.skill(&a[4],Some(v))?.ok_or("skill version not found")?;air_core::policy::Policy::open(Path::new(&a[2]))?.approve_skill(&skill,v)?;}
 #[cfg(feature = "track-b")]
 Some("synthesise") if a.len()==5=>{let mut text=String::new();std::io::Read::take(File::open(&a[4])?,32769).read_to_string(&mut text)?;if text.len()>32768{return Err("sample limit".into())}let samples=serde_json::from_str(&text)?;let c=air_core::synthesis::discover(&a[3],&samples)?.ok_or("no fitting candidate")?;let mut m=air_core::cognition::Memory::open(Path::new(&a[2]))?;println!("Candidate version {} ({} examined, {} training matches); approval required for session",m.publish_skill(&c.skill)?,c.examined,c.train_matches);}
 #[cfg(feature = "track-b")]
 Some("deduce") if a.len()==6=>{use air_core::{indexed::{Indexed,Limits},policy::Policy,deduction::{Rule,apply}};let d=Indexed::open(Path::new(&a[2]),Limits::default())?;let p=Policy::open(Path::new(&a[3]))?;let mut text=String::new();std::io::Read::take(File::open(&a[4])?,4097).read_to_string(&mut text)?;if text.len()>4096{return Err("rule limit".into())}let rule:Rule=serde_json::from_str(&text)?;let r=apply(&d,&p,&a[5],&rule)?;println!("Derived under operator-supplied rule; incomplete={}",r.incomplete);for x in r.results{println!("{} | {} | {} | premises {:?}",x.subject,x.relation,x.object,x.premises);}}
 #[cfg(feature = "track-b")]
 Some("remember") if a.len()==5=>{let m=air_core::cognition::Memory::open(Path::new(&a[2]))?;println!("{}",m.remember(&a[3],&a[4])?);}
 #[cfg(feature = "track-b")]
 Some("recall") if a.len()==4=>{let m=air_core::cognition::Memory::open(Path::new(&a[2]))?;for(e,score)in m.recall(&a[3],256,8)?{println!("{} {:.3} | {} | {}",e.id,score,e.cue,e.outcome);}}
 #[cfg(feature = "track-b")]
 Some("learn-skill") if a.len()==5=>{let mut text=String::new();std::io::Read::take(File::open(&a[4])?,32769).read_to_string(&mut text)?;if text.len()>32768{return Err("demonstration limit".into())}let samples:Vec<(i64,i64,i64)>=serde_json::from_str(&text)?;let s=air_core::skills::induce_binary(&a[3],&samples)?.ok_or("no unique matching procedure")?;let mut m=air_core::cognition::Memory::open(Path::new(&a[2]))?;println!("Candidate skill version {}; demonstration fit only",m.publish_skill(&s)?);}
 #[cfg(feature = "track-b")]
 Some("run-skill") if a.len()>=4&&a.len()<=12=>{let m=air_core::cognition::Memory::open(Path::new(&a[2]))?;let args=a[4..].iter().map(|x|x.parse::<i64>()).collect::<Result<Vec<_>,_>>()?;println!("{}",m.run_skill(&a[3],None,&args)?);}
 #[cfg(feature = "track-b")]
 Some("index-import") if a.len()==4=>{use air_core::{indexed::{Indexed,Limits},curate::curate};let path=Path::new(&a[3]);let _file=OpenOptions::new().write(true).create_new(true).open(path)?;let result=(||->Result<u64,Box<dyn std::error::Error>>{let mut db=Indexed::create(path,Limits::default())?;let mut r=BufReader::new(File::open(&a[2])?);let mut line=String::new();loop{line.clear();let n=std::io::Read::take(&mut r,262145).read_line(&mut line)?;if n==0{break}if n>262144{return Err("line too large".into())}let l=line.trim_end_matches(['\r','\n']);if !l.is_empty()&&!l.starts_with('#'){db.insert(&curate(l)?)?;}}db.len()})();match result{Ok(n)=>println!("Indexed {n} unique unverified claims"),Err(e)=>{let _=std::fs::remove_file(path);return Err(e)}}},
 #[cfg(feature = "track-b")]
 Some("ask") if a.len()==4||a.len()==5=>{use air_core::{indexed::{Indexed,Limits},router::{choose,execute,parse_model_route,Answer,Route}};let db=Indexed::open(Path::new(&a[2]),Limits::default())?;let model=match std::env::var("AIR_MODEL_PORT"){Ok(p)=>Some(air_core::model::LocalModel::new(p.parse()?,&std::env::var("AIR_MODEL_NAME").unwrap_or_else(|_|"local".into()))?),Err(_)=>None};let mut route=choose(&a[3],model.as_ref().map(|m|m as &dyn air_core::router::SemanticRouter))?;if route==Route::Unknown&&a.len()==5{route=parse_model_route(&a[4])?;}match execute(&db,&a[3],route)?{Answer::Claims(r)=>{let lang=match std::env::var("AIR_LANGUAGE").as_deref(){Ok("fr")=>air_core::language::Language::French,Ok("ro")=>air_core::language::Language::Romanian,_=>air_core::language::Language::English};println!("{}",air_core::language::render(&r,lang));},Answer::Number(n)=>println!("{n}"),Answer::Paths(p)=>{println!("Unverified evidence paths:");for x in &p.paths{show(&x.first);show(&x.second);}if p.truncated{println!("Paths truncated");}},Answer::Unknown{suggested_categories}=>println!("Unsupported question; suggested categories: {suggested_categories:?}")}},
 #[cfg(feature = "track-b")]
 Some("curate-text") if a.len()==5=>{use air_core::{indexed::{Indexed,Limits},model::LocalModel};let model=LocalModel::new(std::env::var("AIR_MODEL_PORT")?.parse()?,&std::env::var("AIR_MODEL_NAME").unwrap_or_else(|_|"local".into()))?;let mut text=String::new();std::io::Read::take(File::open(&a[2])?,16385).read_to_string(&mut text)?;let claims=model.extract(&text,&a[4])?;let path=Path::new(&a[3]);let _f=OpenOptions::new().write(true).create_new(true).open(path)?;let result=(||->Result<(),Box<dyn std::error::Error>>{let mut db=Indexed::create(path,Limits::default())?;for f in &claims{db.insert(f)?;}Ok(())})();if let Err(e)=result{let _=std::fs::remove_file(path);return Err(e)}println!("{} extracted claims, unverified",claims.len());},
 Some("doctor") if a.len()==2=>println!("AIR structured knowledge prototype; arch={} os={}; optional local model server supported",std::env::consts::ARCH,std::env::consts::OS),
 Some("import") if a.len()==4=>{let mut s=Store::default();let mut r=BufReader::new(File::open(&a[2])?);let mut line=String::new();let mut n=0;loop{line.clear();let read=std::io::Read::take(&mut r,262145).read_line(&mut line)?;if read==0{break;}if read>262144{return Err("line too large".into());}n+=1;let l=line.trim_end_matches(['\r','\n']);if l.is_empty()||l.starts_with('#'){continue;}s.insert(parse_tsv(l).map_err(|e|format!("line {n}: {e}"))?)?;}
 let path=Path::new(&a[3]);let mut w=BufWriter::new(OpenOptions::new().write(true).create_new(true).open(path)?);if let Err(e)=s.write(&mut w).and_then(|_|w.flush()){drop(w);let _=std::fs::remove_file(path);return Err(e.into());}println!("Imported {} unique records; source claims are not verified",s.len());}
 Some("lookup") if a.len()==5=>{let s=Store::read(BufReader::new(File::open(&a[2])?))?;let f=s.lookup(&a[3],&a[4],100);if f.is_empty(){println!("No matching claim");}else{if f.len()>1{println!("Multiple claims; not resolved");}for x in f{show(x);}}}
 Some("category") if a.len()==4=>{let s=Store::read(BufReader::new(File::open(&a[2])?))?;for f in s.category(&a[3],100){show(f);}}
 _=>return Err(io::Error::new(io::ErrorKind::InvalidInput,"Usage: air-cli review-batch POLICY REVIEWS.json | factual-serve DB POLICY ROUTER.json | doctor | import INPUT.tsv NEW.air | lookup STORE SUBJECT RELATION | category STORE CATEGORY | index-import INPUT.tsv NEW.db | ask DB QUESTION [ROUTE_JSON] | curate-text INPUT NEW.db SOURCE | package-import DB POLICY MANIFEST DATA.tsv | probability MODEL.json | session DB MEMORY POLICY QUESTION | serve DB MEMORY POLICY | dataflow DB MEMORY POLICY PROGRAM.json | plan DB MEMORY POLICY PLAN.json | evaluate DB MEMORY POLICY CASES.json | amt-discover SPEC REPORT | classifier-package REPORT SHA256 NEW_PACKAGE | classifier-run PACKAGE TEXT | classifier-install POLICY PACKAGE SHA256 | select-representation CANDIDATES CRITERIA | amt-stats CHECKPOINT | amt-facts SPEC REPORT NEW_DB | amt-classify SPEC REPORT | amt-inspect CHECKPOINT.safetensors | amt-convert SPEC.json REPORT.json | amt-import REPORT.json MEMORY | teach-route POLICY CATEGORY PHRASE | observe DB STATE NEXT | predict DB STATE | revision-put DB NAME FILE | revision-get DB NAME | revision-rollback DB NAME ID | compact-put DB KEY FILE | compact-get DB KEY | temporal-record DB S R O START END SOURCE | temporal-at DB S R TIME | alias POLICY KIND ALIAS CANONICAL | review POLICY SUBJECT RELATION OBJECT VERDICT REVIEWER RATIONALE | amt-package REPORT SHA256 NEW_PACKAGE | amt-package-run PACKAGE ARGS... | revoke-skill POLICY NAME VERSION | approve-skill POLICY MEMORY NAME VERSION | synthesise MEMORY NAME SAMPLES.json | deduce DB POLICY RULE.json SUBJECT | remember MEMORY CUE OUTCOME | recall MEMORY CUE | learn-skill MEMORY NAME EXAMPLES.json | run-skill MEMORY NAME ARGS...").into())
 }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
