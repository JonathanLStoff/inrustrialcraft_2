pub mod buffer;
pub mod cable;
pub mod electric_item;
pub mod net;
pub mod storage;
pub mod transformer;

pub use buffer::Buffer;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Injected {

    Took { left: i32 },

    Explodes,
}
