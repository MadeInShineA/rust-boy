#[derive(Debug, PartialEq)]
pub enum InstructionHandelingError {
    InstructionNotImplemented(u8),
    UnknownOpCode(u8),
    UnknownOpType(u8),
}
