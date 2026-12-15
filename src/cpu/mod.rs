#[allow(clippy::module_inception)]
mod cpu;
mod errors;
mod registers;

#[cfg(test)]
mod tests;

pub use cpu::Cpu;
