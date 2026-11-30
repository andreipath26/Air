//! Integrated inference coordinator: deterministic fast path, operator aliases, model fallback, reviewed skills and evidence.
use crate::{
    cognition::{Memory, Working},
    indexed::{Indexed, Result, Retrieved},
    language::{render, Language},
    policy::{Policy, Verdict},
    router::{self, Answer, Route, SemanticRouter},
};
#[derive(Debug)]
pub struct Response {
    pub text: String,
    pub path: &'static str,
    pub model_called: bool,
    pub complete: bool,
}
pub struct Engine<'a> {
    pub knowledge: &'a Indexed,
    pub memory: &'a Memory,
    pub policy: &'a Policy,
    pub model: Option<&'a dyn SemanticRouter>,
    pub language: Language,
}
impl Engine<'_> {
    fn canonical(&self, r: Route) -> Result<Route> {
        Ok(match r {
            Route::Lookup { subject, relation } => Route::Lookup {
                subject: self.policy.canonical("subject", &subject)?,
                relation: self.policy.canonical("relation", &relation)?,
            },
            Route::Category { category } => Route::Category {
                category: self.policy.canonical("category", &category)?,
            },
            Route::Chain {
                subject,
                first,
                second,
            } => Route::Chain {
                subject: self.policy.canonical("subject", &subject)?,
                first: self.policy.canonical("relation", &first)?,
                second: self.policy.canonical("relation", &second)?,
            },
            x => x,
        })
    }
    fn render_claims(&self, r: Retrieved) -> Result<String> {
        let mut retained = Retrieved {
            facts: vec![],
            bytes: r.bytes,
            truncated: r.truncated,
        };
        let mut rejected = 0;
        for f in r.facts {
            if self.policy.assessment(&f)?.map(|x| x.verdict) == Some(Verdict::Rejected) {
                rejected += 1;
            } else {
                retained.facts.push(f);
            }
        }
        let mut text = render(&retained, self.language);
        if rejected > 0 {
            text.push_str(&format!("\nExcluded {rejected} operator-rejected claims."));
        }
        for f in &retained.facts {
            if let Some(review) = self.policy.assessment(f)? {
                text.push_str(&format!(
                    "\nOperator review of {:?}: {:?} by {:?}; {:?}",
                    (&f.subject, &f.relation, &f.object),
                    review.verdict,
                    review.reviewer,
                    review.rationale
                ));
            }
        }
        Ok(text)
    }
    pub fn ask(&self, q: &str) -> Result<Response> {
        let mut work = Working::new(512 * 1024);
        if q.len() > 4096 {
            return Err("question limit".into());
        }
        work.push(q.into())?;
        if let Some(x) = q.strip_prefix("classify ") {
            let t = crate::learned_router::Training::open(&self.policy.path)?;
            let learner = crate::learned_router::Learned {
                classifier: t.classifier()?,
            };
            let text = match learner.route(x)? {
                Route::Category { category } => format!("Suggested category: {category}"),
                _ => "No reliable category".into(),
            };
            return Ok(Response {
                text,
                path: "classification",
                model_called: false,
                complete: false,
            });
        }
        if let Some(x) = q.strip_prefix("recall ") {
            let hits = self.memory.recall(x, 128, 4)?;
            let mut t = String::from("Historical cases, not verified current answers:");
            for (e, score) in hits {
                t.push_str(&format!(
                    "\n{} {:.3} {:?} -> {:?}",
                    e.id, score, e.cue, e.outcome
                ));
            }
            return Ok(Response {
                text: t,
                path: "episodic",
                model_called: false,
                complete: false,
            });
        }
        if let Some(x) = q.strip_prefix("skill ") {
            let mut words = x.split_whitespace();
            let name = words.next().ok_or("missing skill name")?;
            let args = words
                .map(str::parse::<i64>)
                .collect::<std::result::Result<Vec<_>, _>>()?;
            if args.len() > 8 {
                return Err("argument limit".into());
            }
            let v = self.memory.latest_version(name)?.ok_or("unknown skill")?;
            let skill = self.memory.skill(name, Some(v))?.ok_or("missing skill")?;
            if !self.policy.skill_approved(&skill, v)? {
                return Err("latest skill version not approved".into());
            }
            let n = crate::skills::execute(&skill, &args)?;
            return Ok(Response {
                text: n.to_string(),
                path: "approved_procedure",
                model_called: false,
                complete: true,
            });
        }
        if let Some(x) = q.strip_prefix("explain causal ") {
            let (start, target) = x.split_once(" -> ").ok_or("expected cause -> effect")?;
            let e = crate::causal::explain(self.knowledge, self.policy, start, target, 4)?;
            let mut text=String::from("Operator-reviewed causal assertions; paths are not proof of causal identification:");
            for path in e.paths {
                for f in path {
                    text.push_str(&format!(
                        "\n{:?} causes {:?} [sources: {:?}]",
                        f.subject, f.object, f.sources
                    ));
                }
            }
            if e.incomplete {
                text.push_str("\nTraversal incomplete");
            }
            work.push(text.clone())?;
            return Ok(Response {
                text,
                path: "causal",
                model_called: false,
                complete: false,
            });
        }
        let mut route = self.canonical(router::choose(q, None)?)?;
        let mut answer = router::execute(self.knowledge, q, route.clone())?;
        let missing = matches!(&answer, Answer::Unknown { .. })
            || matches!(&answer,Answer::Claims(r) if r.facts.is_empty()&&!r.truncated);
        let mut called = false;
        if missing {
            if let Some(m) = self.model {
                called = true;
                match m
                    .route(q)
                    .and_then(router::validate)
                    .and_then(|r| self.canonical(r))
                {
                    Ok(r) => {
                        route = r;
                        answer = router::execute(self.knowledge, q, route)?;
                    }
                    Err(_) => {
                        answer = Answer::Unknown {
                            suggested_categories: crate::curate::categories(q),
                        };
                    }
                }
            }
        }
        // Optional learned category suggestions never claim to resolve a specific question.
        if matches!(&answer, Answer::Unknown { .. })
            && self.policy.path != std::path::Path::new(":memory:")
        {
            let t = crate::learned_router::Training::open(&self.policy.path)?;
            let learner = crate::learned_router::Learned {
                classifier: t.classifier()?,
            };
            if let Route::Category { category } = learner.route(q)? {
                let category = self.policy.canonical("category", &category)?;
                if self.knowledge.has_category(&category)? {
                    let r = self.knowledge.category(&category)?;
                    let text = format!(
                        "Suggested category {:?}; related claims, not a verified answer:\n{}",
                        category,
                        self.render_claims(r)?
                    );
                    work.push(text.clone())?;
                    return Ok(Response {
                        text,
                        path: "learned_category",
                        model_called: called,
                        complete: false,
                    });
                }
            }
        }

        if matches!(&answer, Answer::Unknown { .. })
            && std::env::var("AIR_RESIDUAL").as_deref() == Ok("1")
        {
            if let Some(m) = self.model {
                called = true;
                if let Ok(Some(text)) = m.residual(q) {
                    let text = format!("Unverified neural fallback:\n{text}");
                    work.push(text.clone())?;
                    return Ok(Response {
                        text,
                        path: "neural_residual",
                        model_called: called,
                        complete: false,
                    });
                }
            }
        }
        let (text, path, complete) = match answer {
            Answer::Claims(r) => {
                let complete = !r.truncated
                    && r.facts.len() == 1
                    && self.policy.assessment(&r.facts[0])?.map(|r| r.verdict)
                        == Some(Verdict::Accepted);
                (self.render_claims(r)?, "knowledge", complete)
            }
            Answer::Number(n) => (n.to_string(), "arithmetic", true),
            Answer::Paths(p) => {
                let mut t = String::from("Unverified evidence paths:");
                for x in p.paths {
                    if self.policy.assessment(&x.first)?.map(|r| r.verdict)
                        == Some(Verdict::Rejected)
                        || self.policy.assessment(&x.second)?.map(|r| r.verdict)
                            == Some(Verdict::Rejected)
                    {
                        continue;
                    }
                    t.push_str(&format!("\n{:?} -> {:?}", x.first, x.second));
                }
                (t, "relationship", false)
            }
            Answer::Unknown {
                suggested_categories,
            } => (
                format!("Unsupported question; suggested categories: {suggested_categories:?}"),
                "abstain",
                false,
            ),
        };
        work.push(text.clone())?;
        Ok(Response {
            text,
            path,
            model_called: called,
            complete,
        })
    }
}
#[test]
fn integrated_paths() {
    use crate::{
        indexed::Limits,
        policy::Review,
        skills::{Expr, Skill},
        store::parse_tsv,
    };
    use std::path::Path;
    let mut d = Indexed::create(Path::new(":memory:"), Limits::default()).unwrap();
    d.insert(&parse_tsv("France\tcapital\tParis\tgeo\tsource").unwrap())
        .unwrap();
    let mut m = Memory::open(Path::new(":memory:")).unwrap();
    let p = Policy::open(Path::new(":memory:")).unwrap();
    p.alias("relation", "capital city", "capital").unwrap();
    let s = Skill {
        name: "five".into(),
        arity: 0,
        body: Expr::Const { value: 5 },
    };
    let v = m.publish_skill(&s).unwrap();
    let e = Engine {
        knowledge: &d,
        memory: &m,
        policy: &p,
        model: None,
        language: Language::English,
    };
    assert!(e
        .ask("What is the capital city of France?")
        .unwrap()
        .text
        .contains("Paris"));
    assert!(
        !e.ask("What is the capital city of France?")
            .unwrap()
            .complete
    );
    assert!(e.ask("skill five").is_err());
    p.approve_skill(&s, v).unwrap();
    assert_eq!(e.ask("skill five").unwrap().text, "5");
    p.review(
        "France",
        "capital",
        "Paris",
        &Review {
            verdict: Verdict::Accepted,
            reviewer: "test".into(),
            rationale: "fixture".into(),
        },
    )
    .unwrap();
    assert!(
        e.ask("What is the capital city of France?")
            .unwrap()
            .complete
    );
    assert_eq!(e.ask("calculate 3 * 9").unwrap().text, "27");
}
