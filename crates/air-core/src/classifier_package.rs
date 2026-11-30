//! Portable classifier candidates. Reference scores are evidence claims, not signatures.
use crate::{
    amt_classification::Training, consolidation::digest, indexed::Result, weightless::Classifier,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::Read,
    path::Path,
};
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Package {
    pub format: u32,
    pub teacher_id: String,
    pub report_sha256: String,
    pub labels: Vec<String>,
    pub training: Vec<Training>,
    pub training_sha256: String,
    pub test_total: usize,
    pub student_correct: usize,
    pub student_abstained: usize,
}
impl Package {
    pub fn classifier(&self) -> Result<Classifier> {
        if self.format != 1
            || self.teacher_id.is_empty()
            || self.teacher_id.len() > 512
            || self.report_sha256.len() != 64
            || !self.report_sha256.bytes().all(|b| b.is_ascii_hexdigit())
            || self.training.is_empty()
            || self.training.len() > 256
            || self.test_total == 0
            || self.test_total > 256
            || self.student_abstained > self.test_total
            || self.student_correct > self.test_total - self.student_abstained
            || digest(&serde_json::to_vec(&self.training)?) != self.training_sha256
        {
            return Err("invalid classifier package".into());
        }
        let mut c = Classifier::new(self.labels.clone())?;
        let mut seen = BTreeSet::new();
        for e in &self.training {
            if e.text.trim().is_empty()
                || e.text.len() > 1024
                || !seen.insert(
                    e.text
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                        .to_lowercase(),
                )
            {
                return Err("invalid or duplicate training example".into());
            }
            c.train(&e.label, &e.text)?;
        }
        Ok(c)
    }
    pub fn eligible_for_routing(&self) -> Result<bool> {
        self.classifier()?;
        let mut counts = BTreeMap::new();
        for x in &self.training {
            *counts.entry(&x.label).or_insert(0usize) += 1;
        }
        Ok(self.test_total >= 20
            && self.student_correct * 100 >= self.test_total * 80
            && self.student_abstained * 100 <= self.test_total * 10
            && self
                .labels
                .iter()
                .all(|l| counts.get(l).copied().unwrap_or(0) >= 2))
    }
}
pub fn build(raw: &[u8], expected_hash: &str) -> Result<Package> {
    if raw.len() > 1048576 || digest(raw) != expected_hash {
        return Err("report integrity".into());
    }
    let v: serde_json::Value = serde_json::from_slice(raw)?;
    let training: Vec<Training> = serde_json::from_value(v["training"].clone())?;
    let get = |k: &str| -> Result<usize> { Ok(v[k].as_u64().ok_or("missing metric")?.try_into()?) };
    let p = Package {
        format: 1,
        teacher_id: v["teacher_id"].as_str().ok_or("teacher identity")?.into(),
        report_sha256: expected_hash.into(),
        labels: serde_json::from_value(v["labels"].clone())?,
        training_sha256: digest(&serde_json::to_vec(&training)?),
        training,
        test_total: get("test_total")?,
        student_correct: get("student_correct")?,
        student_abstained: get("student_abstained")?,
    };
    p.classifier()?;
    Ok(p)
}
pub fn load(path: &Path) -> Result<Package> {
    let mut raw = vec![];
    File::open(path)?.take(1048577).read_to_end(&mut raw)?;
    if raw.len() > 1048576 {
        return Err("package limit".into());
    }
    let p: Package = serde_json::from_slice(&raw)?;
    p.classifier()?;
    Ok(p)
}
#[test]
fn candidate_not_automatically_eligible() {
    let v = serde_json::json!({"teacher_id":"mock","labels":["auto","math"],"training":[{"text":"diesel engine","label":"auto"},{"text":"integer addition","label":"math"}],"test_total":6,"student_correct":5,"student_abstained":0});
    let raw = serde_json::to_vec(&v).unwrap();
    let p = build(&raw, &digest(&raw)).unwrap();
    assert_eq!(
        p.classifier()
            .unwrap()
            .classify("diesel engine")
            .unwrap()
            .unwrap()
            .0,
        "auto"
    );
    assert!(!p.eligible_for_routing().unwrap());
}
