//! Role: workspace情報とリポジトリ固有の解析条件・制限・可視性設定を公開する。
//! Cargo workspace declarations and the shared visibility policy.
//!
//! Edges include every declared normal, development, build, and target-specific
//! dependency on a workspace member, including optional dependencies. Identity
//! comes from canonical manifest paths rather than a dependency's alias or name.

mod metadata;
mod model;
mod policy;
mod style;

#[cfg(test)]
mod tests;

pub use policy::{
    AnalysisSettings, DiagramTargets, Diagrams, ForbiddenText, Limits, Policy, RequiredText,
};
pub use style::{StyleException, StylePolicy, StyleRule};

pub use model::{Dependency, Package, Target, Workspace};
