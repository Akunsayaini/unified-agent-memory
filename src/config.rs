//! Strict, optional runtime configuration. Local providers are explicitly configured trusted code.
use crate::{
    advanced::RankOptions,
    embedding::{CachedProvider, CommandProvider, EmbeddingProvider, Role},
    Engine, Hit, Recall, Vector,
};
use anyhow::{ensure, Result};
use serde::Deserialize;
use std::{
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Debug, Default, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Minimal,
    Balanced,
    Advanced,
    #[default]
    Adaptive,
}
#[derive(Debug, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub engine: EngineOptions,
    pub storage: Storage,
    pub retrieval: Retrieval,
    pub embeddings: Embeddings,
    pub context: ContextOptions,
    pub learning: Learning,
    pub consolidation: Learning,
}
#[derive(Debug, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct EngineOptions {
    pub mode: Mode,
}
#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Storage {
    pub path: PathBuf,
    pub scope: String,
}
impl Default for Storage {
    fn default() -> Self {
        Self {
            path: "uam.db".into(),
            scope: "default".into(),
        }
    }
}
#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Retrieval {
    pub limit: usize,
    pub byte_budget: usize,
    pub ranking: RankOptions,
}
impl Default for Retrieval {
    fn default() -> Self {
        Self {
            limit: 8,
            byte_budget: 8192,
            ranking: Default::default(),
        }
    }
}
#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Embeddings {
    pub enabled: bool,
    pub program: Option<PathBuf>,
    pub args: Vec<String>,
    pub model: String,
    pub timeout_seconds: u64,
    pub cache_entries: usize,
    pub cache_bytes: usize,
}
impl Default for Embeddings {
    fn default() -> Self {
        Self {
            enabled: false,
            program: None,
            args: vec![],
            model: String::new(),
            timeout_seconds: 120,
            cache_entries: 256,
            cache_bytes: 4 * 1024 * 1024,
        }
    }
}
#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ContextOptions {
    pub byte_budget: usize,
}
impl Default for ContextOptions {
    fn default() -> Self {
        Self { byte_budget: 4096 }
    }
}
#[derive(Debug, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Learning {
    pub queue_on_close: bool,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let file = std::fs::File::open(path)?;
        let mut data = String::new();
        file.take(65537).read_to_string(&mut data)?;
        ensure!(data.len() <= 65536, "configuration too large");
        let config: Self = toml::from_str(&data)?;
        config.validate()?;
        Ok(config)
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(
            !self.storage.scope.trim().is_empty() && !self.storage.path.as_os_str().is_empty(),
            "invalid storage configuration"
        );
        ensure!(
            (1..=100).contains(&self.retrieval.limit)
                && (1..=1024 * 1024).contains(&self.retrieval.byte_budget),
            "invalid retrieval budget"
        );
        ensure!(
            (128..=1024 * 1024).contains(&self.context.byte_budget),
            "invalid context budget"
        );
        let r = &self.retrieval.ranking;
        for w in [
            r.keyword_weight,
            r.vector_weight,
            r.structured_weight,
            r.metadata_weight,
            r.relationship_weight,
            r.lexical_rerank_weight,
        ] {
            ensure!((0.0..=1.0).contains(&w), "invalid ranking weight");
        }
        ensure!((1.0..=1000.0).contains(&r.rrf_k), "invalid rank constant");
        ensure!(
            (1..=600).contains(&self.embeddings.timeout_seconds)
                && self.embeddings.cache_entries <= 4096
                && self.embeddings.cache_bytes <= 64 * 1024 * 1024,
            "invalid embedding limits"
        );
        if self.embeddings.enabled {
            ensure!(
                self.engine.mode != Mode::Minimal,
                "minimal mode cannot enable automatic embeddings"
            );
            ensure!(
                self.embeddings
                    .program
                    .as_ref()
                    .is_some_and(|p| p.is_absolute())
                    && !self.embeddings.model.trim().is_empty(),
                "enabled embedding provider requires an absolute executable path and model id"
            );
        }
        Ok(())
    }
}
pub struct Runtime {
    pub config: Config,
    provider: Option<CachedProvider<CommandProvider>>,
}
impl Runtime {
    pub fn new(config: Config) -> Result<Self> {
        config.validate()?;
        let e = &config.embeddings;
        let provider = if e.enabled {
            Some(CachedProvider::new(
                CommandProvider {
                    program: e.program.clone().expect("validated path"),
                    args: e.args.clone(),
                    model: e.model.clone(),
                    timeout: Duration::from_secs(e.timeout_seconds),
                },
                e.cache_entries,
                e.cache_bytes,
            ))
        } else {
            None
        };
        Ok(Self { config, provider })
    }
    pub fn clear_cache(&mut self) {
        if let Some(p) = &mut self.provider {
            p.clear();
        }
    }
    /// Route context retrieval through the same configured mode as explicit recall.
    pub fn pack_context(
        &mut self,
        engine: &Engine,
        query: &str,
        session: Option<i64>,
        budget: usize,
        counter: &impl crate::context::Counter,
    ) -> Result<crate::context::ContextResult> {
        let selected = if query.trim().is_empty() {
            None
        } else {
            Some(self.recall(
                engine,
                Recall {
                    query: query.into(),
                    kind: None,
                    limit: self.config.retrieval.limit,
                    byte_budget: self.config.retrieval.byte_budget,
                    vector: None,
                },
            )?)
        };
        engine.pack_context_with_hits(query, session, budget, counter, selected)
    }
    pub fn recall(&mut self, engine: &Engine, mut q: Recall) -> Result<Vec<Hit>> {
        q.limit = q.limit.min(self.config.retrieval.limit);
        q.byte_budget = q.byte_budget.min(self.config.retrieval.byte_budget);
        match self.config.engine.mode {
            Mode::Minimal => {
                ensure!(q.vector.is_none(), "minimal mode does not use vectors");
                engine.recall(&q)
            }
            Mode::Balanced | Mode::Adaptive => {
                if let Some(p) = &mut self.provider {
                    Ok(engine
                        .adaptive_recall(&q, p, self.config.engine.mode == Mode::Balanced)?
                        .hits)
                } else {
                    engine.recall(&q)
                }
            }
            Mode::Advanced => {
                if q.vector.is_none() && !q.query.trim().is_empty() {
                    if let Some(p) = &mut self.provider {
                        let model = p.model_id().to_owned();
                        if let Ok(v) = p.embed(Role::Query, std::slice::from_ref(&q.query)) {
                            if let Some(values) = v.into_iter().next() {
                                q.vector = Some(Vector { model, values });
                            }
                        }
                    }
                }
                match engine.ranked_recall(&q, &self.config.retrieval.ranking) {
                    Ok(h) => Ok(h),
                    Err(err) if q.vector.is_some() => {
                        q.vector = None;
                        engine
                            .ranked_recall(&q, &self.config.retrieval.ranking)
                            .map_err(|_| err)
                    }
                    Err(err) => Err(err),
                }
            }
        }
    }
}
