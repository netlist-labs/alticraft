# alticraft-core

Units and plane geometry for [AltiCraft](https://github.com/netlist-labs/alticraft), open-source
schematic capture and PCB layout written in Rust.

Board and schematic coordinates mix metric and imperial values: a 0.5 mm pitch part sits next to a
100 mil header. This crate stores every length as a whole number of nanometres, so both systems
are exact and two values compare equal when they are the same distance.

- `Length`: a distance in nanometres. It converts to and from millimetres, micrometres, mils and
  inches, parses text such as `0.254mm` or `10 mil` without passing through a float, and prints
  text that reads back as the same length.
- `Point` and `Rect`: positions and axis-aligned rectangles built from `Length`.

Arithmetic that can overflow returns `Option`, and parsing returns `Result`: nothing in this crate
panics on its input.

```rust
use alticraft_core::{Length, Unit};

let pitch: Length = "100mil".parse()?;
assert_eq!(pitch, Length::from_nm(2_540_000));
assert_eq!(pitch.to_string(), "2.54mm");
assert_eq!(pitch.display_in(Unit::Mil).to_string(), "100mil");
# Ok::<(), alticraft_core::LengthError>(())
```

This crate is at an early stage and its interface will change before 1.0.

## Licence

MIT OR Apache-2.0, at your option. The AltiCraft name and logo are covered separately; see the
repository's `LICENSE-BRAND`.
