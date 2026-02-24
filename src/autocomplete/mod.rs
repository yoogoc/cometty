//! 自动补全系统
//! 提供命令行补全功能，支持命令、历史、文件路径等多种补全源

pub mod engine;
pub mod source;
pub mod filtering;

pub use engine::{AutocompleteEngine, MenuState};
pub use source::{
    Completion, CompletionKind, CompletionSource, CompletionContext, CompletionProvider,
    CommandSource, HistorySource, FileSystemSource, EnvVarSource,
};
pub use filtering::{FilteringEngine, MatchHighlight, SmartSorter};