//! Units and plane geometry for AltiCraft.
//!
//! Every length is a whole number of nanometres ([`Length`]), so metric and imperial values are
//! both exact: one mil is 25 400 nm and one millimetre is 1 000 000 nm. [`Point`] and [`Rect`]
//! are built from it.
//!
//! Nothing here panics on its input. Arithmetic that can overflow returns `Option`, and parsing
//! returns `Result`.
//!
//! ```
//! use alticraft_core::{Length, Unit};
//!
//! let pitch: Length = "100mil".parse()?;
//! assert_eq!(pitch, Length::from_nm(2_540_000));
//! assert_eq!(pitch.to_string(), "2.54mm");
//! assert_eq!(pitch.display_in(Unit::Mil).to_string(), "100mil");
//! # Ok::<(), alticraft_core::LengthError>(())
//! ```

mod geometry;
mod length;

pub use geometry::{Point, Rect};
pub use length::{Length, LengthDisplay, LengthError, Unit};
