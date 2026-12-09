//! The four queries over a `Project` (ST-113): `map` and `symbol`, `slice`, `impact`.

mod impact;
mod map;
mod slice;

pub use impact::Impact;
pub use slice::{QueryError, Slice};
