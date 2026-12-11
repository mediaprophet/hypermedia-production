//! Animation and presentation show timeline module.

pub mod anim;
pub mod path;
pub mod show;
pub mod timeline;

pub use anim::{AnimClass, AnimStart, Animation, EffectTiming, Sequence};
pub use path::MotionPath;
pub use show::{LinkJump, ShowAction, ShowState, safe_url, show_order};
pub use timeline::{StepInfo, Timeline};
