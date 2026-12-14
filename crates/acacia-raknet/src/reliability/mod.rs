// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
mod congestion;
mod recv;
mod send;

pub use recv::{RecvError, RecvLimits};
pub(crate) use recv::RecvState;
pub(crate) use send::SendQueue;

pub const CHANNELS: usize = 32;

#[cfg(test)]
mod tests;
