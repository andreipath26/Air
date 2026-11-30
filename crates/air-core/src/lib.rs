//! Research prototype; no general intelligence implementation yet.
pub mod store;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Representation {
    Fact,
    Concept,
    Procedure,
    Pattern,
    StateMachine,
    Neural,
}
#[derive(Debug, Clone, Copy)]
pub struct Budget {
    pub max_bytes: u64,
    pub max_steps: u64,
}
impl Budget {
    pub fn permits(&self, bytes: u64, steps: u64) -> bool {
        bytes <= self.max_bytes && steps <= self.max_steps
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn budget_boundaries() {
        let b = Budget {
            max_bytes: 1024,
            max_steps: 10,
        };
        assert!(b.permits(1024, 10));
        assert!(!b.permits(1025, 10));
        assert!(!b.permits(1024, 11));
    }
}

#[cfg(feature = "track-b")]
pub mod curate;
pub mod indexed;
#[cfg(feature = "track-b")]
pub mod router;

#[cfg(feature = "track-b")]
pub mod model;
#[cfg(feature = "track-b")]
pub mod reasoning;

#[cfg(feature = "track-b")]
pub mod associative;
#[cfg(feature = "track-b")]
pub mod cognition;
#[cfg(feature = "track-b")]
pub mod evidence;
#[cfg(feature = "track-b")]
pub mod language;
pub mod skills;

#[cfg(feature = "track-b")]
pub mod deduction;
#[cfg(feature = "track-b")]
pub mod engine;
pub mod policy;
pub mod synthesis;

#[cfg(feature = "track-b")]
pub mod causal;
pub mod consolidation;
#[cfg(feature = "track-b")]
pub mod packages;
#[cfg(feature = "track-b")]
pub mod probability;

#[cfg(feature = "track-b")]
pub mod compact;
#[cfg(feature = "track-b")]
pub mod evaluation;
#[cfg(feature = "track-b")]
pub mod plan;
#[cfg(feature = "track-b")]
pub mod temporal;
pub mod verification;

#[cfg(feature = "track-b")]
pub mod dataflow;
#[cfg(feature = "track-b")]
pub mod prediction;
#[cfg(feature = "track-b")]
pub mod runtime;
#[cfg(feature = "track-b")]
pub mod weightless;

#[cfg(feature = "track-b")]
pub mod diagnostics;
#[cfg(feature = "track-b")]
pub mod learned_router;
#[cfg(feature = "track-b")]
pub mod revision;

#[cfg(feature = "track-b")]
pub mod amt;
#[cfg(feature = "track-b")]
pub mod checkpoint;

#[cfg(feature = "track-b")]
pub mod amt_classification;
#[cfg(feature = "track-b")]
pub mod amt_knowledge;

#[cfg(feature = "track-b")]
pub mod intelligence_package;

#[cfg(feature = "track-b")]
pub mod elicitation;

#[cfg(feature = "track-b")]
pub mod classifier_package;
#[cfg(feature = "track-b")]
pub mod lexical;
#[cfg(feature = "track-b")]
pub mod representation_selection;

#[cfg(feature = "track-b")]
pub mod discovery;
#[cfg(feature = "track-b")]
pub mod prefetch;

#[cfg(feature = "track-b")]
pub mod factual;

pub mod coding;
pub mod python_repairs;

pub mod ast_index;
pub mod dependency_slice;
pub mod distillation;

pub mod compiler_repair;

pub mod incremental_syntax;
pub mod patch;
pub mod sandbox;
pub mod systems_diagnostics;
pub mod systems_language;

pub mod systems_dependency;

pub mod polyglot;

pub mod htn;

pub mod invariants;

pub mod enterprise_languages;

pub mod ci_diagnostics;
pub mod github_policy;

pub mod hot_swap;

pub mod adversarial;

pub mod collection_coding;
pub mod executable_coding;
pub mod program_ir;
