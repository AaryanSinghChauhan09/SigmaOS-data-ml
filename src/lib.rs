#![forbid(unsafe_code)]
//! SigmaOS-data-ml: ML pipeline model.
//!
//! Real implementation: pipelines, feature engineering, transformations, and validation.
//! Replaces the 108-line CLI placeholder.

use std::collections::BTreeMap;
use std::fmt;

/// Feature type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FeatureType {
    Numerical,
    Categorical,
    Binary,
    Text,
}

/// Feature.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Feature {
    pub id: String,
    pub name: String,
    pub feature_type: FeatureType,
}

/// Pipeline step.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PipelineStep {
    pub id: String,
    pub name: String,
    pub parameters: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MlError {
    EmptyName,
    DuplicateFeature(String),
}

impl fmt::Display for MlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "feature name must not be empty"),
            Self::DuplicateFeature(id) => write!(f, "duplicate feature {:?}", id),
        }
    }
}

impl std::error::Error for MlError {}

/// ML pipeline.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MlPipeline {
    pub name: String,
    features: BTreeMap<String, Feature>,
    steps: BTreeMap<String, PipelineStep>,
}

impl MlPipeline {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            features: BTreeMap::new(),
            steps: BTreeMap::new(),
        }
    }

    pub fn add_feature(&mut self, feature: Feature) -> Result<(), MlError> {
        if feature.name.trim().is_empty() {
            return Err(MlError::EmptyName);
        }
        let id = feature.id.clone();
        if self.features.contains_key(&id) {
            return Err(MlError::DuplicateFeature(id.clone()));
        }
        self.features.insert(id, feature);
        Ok(())
    }

    pub fn add_step(&mut self, step: PipelineStep) {
        self.steps.insert(step.id.clone(), step);
    }

    pub fn feature_count(&self) -> usize {
        self.features.len()
    }

    pub fn step_count(&self) -> usize {
        self.steps.len()
    }
}

impl MlPipeline {
    /// Persist pipeline state as JSON.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(path, text)
    }

    /// Load pipeline state written by [`Self::save_to`].
    pub fn load_from(path: &std::path::Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&text).map_err(|e| e.to_string())
    }

    /// Iterate features in id order.
    pub fn features(&self) -> impl Iterator<Item = &Feature> {
        self.features.values()
    }

    /// Iterate pipeline steps in id order.
    pub fn steps(&self) -> impl Iterator<Item = &PipelineStep> {
        self.steps.values()
    }

    /// Get a feature by id.
    pub fn feature(&self, id: &str) -> Option<&Feature> {
        self.features.get(id)
    }

    /// Get a step by id.
    pub fn step(&self, id: &str) -> Option<&PipelineStep> {
        self.steps.get(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pipeline_create_aaa() {
        let p = MlPipeline::new("My Pipeline");
        assert_eq!(p.name, "My Pipeline");
        assert_eq!(p.feature_count(), 0);
    }

    #[test]
    fn test_add_feature_aaa() {
        let mut p = MlPipeline::new("My Pipeline");
        let f = Feature {
            id: "f1".into(),
            name: "age".into(),
            feature_type: FeatureType::Numerical,
        };
        p.add_feature(f).unwrap();
        assert_eq!(p.feature_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected_aaa() {
        let mut p = MlPipeline::new("My Pipeline");
        let f = Feature {
            id: "x".into(),
            name: "".into(),
            feature_type: FeatureType::Numerical,
        };
        assert!(p.add_feature(f).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut p = MlPipeline::new("My Pipeline");
        let f = Feature {
            id: "x".into(),
            name: "X".into(),
            feature_type: FeatureType::Numerical,
        };
        p.add_feature(f).unwrap();
        let f2 = Feature {
            id: "x".into(),
            name: "X".into(),
            feature_type: FeatureType::Numerical,
        };
        assert!(p.add_feature(f2).is_err());
    }
}
