// Instruction structure and names are based on https://gbdev.io/pandocs/CPU_Instruction_Set.html
// Instructions handeling and timings are based on https://gekkio.fi/files/gb-docs/gbctr.pdf
use core::{fmt, panic};
use std::fmt::Debug;

use crate::{
    cpu::{
        errors::InstructionHandelingError,
        registers::{Flags, Registers},
    },
    memory_bus::MemoryBus,
};

#[derive(Debug, Default)]
pub struct Type0InstructionHandler {}

macro_rules! test_println {
    ($($arg:tt)*) => {
        if cfg!(test) {
            println!($($arg)*)
        }
    };
}

impl Type0InstructionHandler {
    fn handle_instruction(
        &self,
        instruction: u8,
        cycle_counter: &mut u64,
        registers: &mut Registers,
    ) -> Result<(), InstructionHandelingError> {
        Err(InstructionHandelingError::InstructionNotImplemented(
            instruction,
        ))
    }
}

#[derive(Debug, Default)]
pub struct Type1InstructionHandler {}

impl Type1InstructionHandler {
    fn handle_instruction(
        &self,
        instruction: u8,
        cycle_counter: &mut u64,
        registers: &mut Registers,
        memory: &mut impl MemoryBus,
        is_halting: &mut bool,
    ) -> Result<(), InstructionHandelingError> {
        test_println!("Type 1 instruction: {instruction:08b}");

        // if destination_register and source_register == [hl]
        if instruction == 0b01110110 {
            // halt
            test_println!("halt");
            *cycle_counter += 1;
            *is_halting = true;
            Ok(())
        } else {
            // ld r8, r8
            test_println!("ld r8, r8");
            *cycle_counter += 1;
            let destination_register: u8 = (instruction & 0b00111000) >> 3;
            let source_register_bits: u8 = instruction & 0b00000111;
            let (source_register_value, was_hl_loaded): (u8, bool) =
                registers.get_r8_register_value(source_register_bits, memory);

            if was_hl_loaded || destination_register == 0b110 {
                *cycle_counter += 1
            }

            registers.set_r8_register_value(destination_register, source_register_value, memory);
            Ok(())
        }
    }
}

#[derive(Debug, Default)]
pub struct Type2InstructionHandler {}

impl Type2InstructionHandler {
    fn handle_instruction(
        &self,
        instruction: u8,
        cycle_counter: &mut u64,
        registers: &mut Registers,
        memory: &impl MemoryBus,
    ) -> Result<(), InstructionHandelingError> {
        test_println!("Type 2 instruction: {instruction:08b}");
        let op_code: u8 = (instruction & 0b11111000) >> 3;
        let operand: u8 = instruction & 0b00000111;

        test_println!("Op code: {op_code:05b} Operand: {operand:03b}");
        let (r8_register_value, was_hl_loaded) = registers.get_r8_register_value(operand, memory);

        if was_hl_loaded {
            *cycle_counter += 1
        }

        let old_a_value: u8 = registers.a;

        match op_code {
            0b10000 => {
                // add a, r8
                test_println!("add a, r8");
                *cycle_counter += 1;
                registers.a = old_a_value.wrapping_add(r8_register_value);
                registers.set_add_flags(old_a_value, r8_register_value, 0);
                Ok(())
            }
            0b10001 => {
                // adc a, r8
                test_println!("adc a, r8");
                *cycle_counter += 1;
                let carry_value: u8 = if registers.f & Flags::C as u8 != 0 {
                    1
                } else {
                    0
                };
                registers.a = old_a_value
                    .wrapping_add(r8_register_value)
                    .wrapping_add(carry_value);
                registers.set_add_flags(old_a_value, r8_register_value, carry_value);
                Ok(())
            }
            0b10010 => {
                // sub a, r8
                test_println!("sub a, r8");
                *cycle_counter += 1;
                registers.a = old_a_value.wrapping_sub(r8_register_value);
                registers.set_sub_flags(old_a_value, r8_register_value, 0);
                Ok(())
            }
            0b10011 => {
                // sbc a, r8
                test_println!("sbc a, r8");
                *cycle_counter += 1;
                let carry_value: u8 = if registers.f & Flags::C as u8 != 0 {
                    1
                } else {
                    0
                };
                registers.a = old_a_value
                    .wrapping_sub(r8_register_value)
                    .wrapping_sub(carry_value);
                registers.set_sub_flags(old_a_value, r8_register_value, carry_value);
                Ok(())
            }
            0b10100 => {
                // and , r8
                test_println!("and a, r8");
                *cycle_counter += 1;
                registers.a &= r8_register_value;
                registers.set_logical_flags(registers.a, true);
                Ok(())
            }
            0b10101 => {
                // xor a, r8
                test_println!("xor a, r8");
                *cycle_counter += 1;
                registers.a ^= r8_register_value;
                registers.set_logical_flags(registers.a, false);
                Ok(())
            }
            0b10110 => {
                // or a, r8
                test_println!("or a, r8");
                *cycle_counter += 1;
                registers.a |= r8_register_value;
                registers.set_logical_flags(registers.a, false);
                Ok(())
            }
            0b10111 => {
                // cp a, r8
                test_println!("cp a, r8");
                *cycle_counter += 1;
                registers.set_sub_flags(old_a_value, r8_register_value, 0);
                Ok(())
            }
            _ => Err(InstructionHandelingError::UnknownOpCode(op_code)),
        }
    }
}

#[derive(Debug, Default)]
pub struct Type3InstructionHandler {}

impl Type3InstructionHandler {
    fn handle_instruction(
        &self,
        instruction: u8,
        cycle_counter: &mut u64,
        registers: &mut Registers,
        memory: &mut impl MemoryBus,
    ) -> Result<(), InstructionHandelingError> {
        test_println!("Type 3 instruction: {instruction:08b}");

        let old_a_value: u8 = registers.a;

        match instruction {
            // ===== a, imm8 operations =====
            0b11000110 => {
                // add a, imm8
                test_println!("add a, imm8");
                *cycle_counter += 1;
                let n: u8 = memory.read_byte(registers.pc);
                registers.pc = registers.pc.wrapping_add(1);
                *cycle_counter += 1;

                registers.a = old_a_value.wrapping_add(n);
                registers.set_add_flags(old_a_value, n, 0);
                Ok(())
            }
            0b11001110 => {
                // adc a, imm8
                test_println!("adc a, imm8");
                *cycle_counter += 1;
                let n: u8 = memory.read_byte(registers.pc);
                registers.pc = registers.pc.wrapping_add(1);
                *cycle_counter += 1;

                let carry_value: u8 = if registers.f & Flags::C as u8 != 0 {
                    1
                } else {
                    0
                };
                registers.a = old_a_value.wrapping_add(n).wrapping_add(carry_value);
                registers.set_add_flags(old_a_value, n, carry_value);
                Ok(())
            }
            0b11010110 => {
                // sub a, imm8
                test_println!("sub a, imm8");
                *cycle_counter += 1;
                let n: u8 = memory.read_byte(registers.pc);
                registers.pc = registers.pc.wrapping_add(1);
                *cycle_counter += 1;

                registers.a = old_a_value.wrapping_sub(n);
                registers.set_sub_flags(old_a_value, n, 0);
                Ok(())
            }
            0b11011110 => {
                // sbc a, imm8
                test_println!("sbc a, imm8");
                *cycle_counter += 1;
                let n: u8 = memory.read_byte(registers.pc);
                registers.pc = registers.pc.wrapping_add(1);
                *cycle_counter += 1;

                let carry_value: u8 = if registers.f & Flags::C as u8 != 0 {
                    1
                } else {
                    0
                };
                registers.a = old_a_value.wrapping_sub(n).wrapping_sub(carry_value);
                registers.set_sub_flags(old_a_value, n, carry_value);
                Ok(())
            }
            0b11100110 => {
                // and a, imm8
                test_println!("and a, imm8");
                *cycle_counter += 1;
                let n: u8 = memory.read_byte(registers.pc);
                registers.pc = registers.pc.wrapping_add(1);
                *cycle_counter += 1;

                registers.a &= n;
                registers.set_logical_flags(registers.a, true);
                Ok(())
            }
            0b11101110 => {
                // xor a, imm8
                test_println!("xor a, imm8");
                *cycle_counter += 1;
                let n: u8 = memory.read_byte(registers.pc);
                registers.pc = registers.pc.wrapping_add(1);
                *cycle_counter += 1;

                registers.a ^= n;
                registers.set_logical_flags(registers.a, false);
                Ok(())
            }
            0b11110110 => {
                // or a, imm8
                test_println!("or a, imm8");
                *cycle_counter += 1;
                let n: u8 = memory.read_byte(registers.pc);
                registers.pc = registers.pc.wrapping_add(1);
                *cycle_counter += 1;

                registers.a |= n;
                registers.set_logical_flags(registers.a, false);
                Ok(())
            }
            0b11111110 => {
                // cp a, imm8
                test_println!("cp a, imm8");
                *cycle_counter += 1;
                let n: u8 = memory.read_byte(registers.pc);
                registers.pc = registers.pc.wrapping_add(1);
                *cycle_counter += 1;

                registers.set_sub_flags(old_a_value, n, 0);
                Ok(())
            }

            // ===== Control flow =====
            _ if instruction & 0b11100111 == 0b11000000 => {
                // ret cond
                test_println!("ret cond");
                *cycle_counter += 1;
                let condition_bits: u8 = (instruction & 0b00011000) >> 3;

                if registers.should_execute(condition_bits) {
                    *cycle_counter += 1;
                    let nn_lsb: u8 = memory.read_byte(registers.sp);
                    registers.sp = registers.sp.wrapping_add(1);
                    *cycle_counter += 1;

                    let nn_msb: u8 = memory.read_byte(registers.sp);
                    registers.sp = registers.sp.wrapping_add(1);
                    *cycle_counter += 1;

                    registers.pc = ((nn_msb as u16) << 8) | nn_lsb as u16;
                    *cycle_counter += 1
                } else {
                    *cycle_counter += 1
                }
                Ok(())
            }
            // ret
            0b11001001 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),
            // reti
            0b11011001 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),
            _ if instruction & 0b11100111 == 0b11000010 => {
                // jp cond, imm16
                test_println!("jp cond, imm16");
                *cycle_counter += 1;
                let condition_bits: u8 = (instruction & 0b00011000) >> 3;

                let nn_lsb: u8 = memory.read_byte(registers.pc);
                registers.pc = registers.pc.wrapping_add(1);
                *cycle_counter += 1;

                let nn_msb: u8 = memory.read_byte(registers.pc);
                registers.pc = registers.pc.wrapping_add(1);
                *cycle_counter += 1;

                if registers.should_execute(condition_bits) {
                    *cycle_counter += 1;
                    registers.pc = ((nn_msb as u16) << 8) | nn_lsb as u16;
                }
                Ok(())
            }
            // jp imm16
            0b11000011 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),
            // jp hl
            0b11101001 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),
            _ if instruction & 0b11100111 == 0b11000100 => {
                // call cond, imm16
                test_println!("call cond, imm16");
                *cycle_counter += 1;
                let condition_bits: u8 = (instruction & 0b00011000) >> 3;

                let nn_lsb: u8 = memory.read_byte(registers.pc);
                registers.pc = registers.pc.wrapping_add(1);
                *cycle_counter += 1;

                let nn_msb: u8 = memory.read_byte(registers.pc);
                registers.pc = registers.pc.wrapping_add(1);
                *cycle_counter += 1;

                if registers.should_execute(condition_bits) {
                    registers.sp = registers.sp.wrapping_sub(1);
                    let pc_msb: u8 = ((registers.pc & 0b1111111100000000) >> 8) as u8;
                    memory.write_byte(registers.sp, pc_msb);
                    registers.sp = registers.sp.wrapping_sub(1);
                    *cycle_counter += 1;

                    let pc_lsb: u8 = (registers.pc & 0b0000000011111111) as u8;
                    memory.write_byte(registers.sp, pc_lsb);
                    *cycle_counter += 1;

                    registers.pc = ((nn_msb as u16) << 8) | nn_lsb as u16;
                    *cycle_counter += 1
                }
                Ok(())
            }
            // call imm16
            0b11001101 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),
            _ if instruction & 0b11000111 == 0b11000111 => {
                // rst tgt3
                test_println!("rst tgt3");
                *cycle_counter += 1;

                let target: u8 = (instruction & 0b00111000) >> 3;
                registers.sp = registers.sp.wrapping_sub(1);
                *cycle_counter += 1;

                let pc_msb: u8 = ((registers.pc & 0b1111111100000000) >> 8) as u8;
                memory.write_byte(registers.sp, pc_msb);
                registers.sp = registers.sp.wrapping_sub(1);
                *cycle_counter += 1;

                let pc_lsb: u8 = (registers.pc & 0b0000000011111111) as u8;
                memory.write_byte(registers.sp, pc_lsb);
                registers.pc = (target as u16) * 8;
                *cycle_counter += 1;
                Ok(())
            }

            // ===== Stack operations (r16stk) =====
            _ if instruction & 0b11001111 == 0b11000001 => {
                // pop r16stk
                test_println!("pop r16stk");
                *cycle_counter += 1;
                let register_bits: u8 = (instruction & 0b00110000) >> 4;

                let lsb: u8 = memory.read_byte(registers.sp);
                registers.sp = registers.sp.wrapping_add(1);
                *cycle_counter += 1;

                let msb: u8 = memory.read_byte(registers.sp);
                registers.sp = registers.sp.wrapping_add(1);
                *cycle_counter += 1;

                let new_register_value: u16 = ((msb as u16) << 8) | lsb as u16;
                registers.set_r16_register_stack_value(register_bits, new_register_value);
                Ok(())
            }
            _ if instruction & 0b11001111 == 0b11000101 => {
                // push r16stk
                test_println!("push r16stk");
                *cycle_counter += 1;
                let register_bits: u8 = (instruction & 0b00110000) >> 4;

                registers.sp = registers.sp.wrapping_sub(1);
                *cycle_counter += 1;

                let register_value: u16 = registers.get_r16_register_stack_value(register_bits);
                let register_value_msb: u8 = ((register_value & 0b1111111100000000) >> 8) as u8;
                let register_value_lsb: u8 = (register_value & 0b0000000011111111) as u8;
                memory.write_byte(registers.sp, register_value_msb);
                *cycle_counter += 1;

                registers.sp = registers.sp.wrapping_sub(1);
                memory.write_byte(registers.sp, register_value_lsb);
                *cycle_counter += 1;
                Ok(())
            }

            // ===== Prefix =====
            // CB prefix
            0b11001011 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),

            // ===== Memory / a operations =====
            // ldh [c], a
            0b11100010 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),
            // ldh [imm8], a
            0b11100000 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),
            // ld [imm16], a
            0b11101010 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),
            // ldh a, [c]
            0b11110010 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),
            // ldh a, [imm8]
            0b11110000 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),
            // ld a, [imm16]
            0b11111010 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),

            // ===== sp operations =====
            // add sp, imm8
            0b11101000 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),
            // ld hl, sp + imm8
            0b11111000 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),
            // ld sp, hl
            0b11111001 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),

            // ===== Misc =====
            // di
            0b11110011 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),
            // ei
            0b11111011 => Err(InstructionHandelingError::InstructionNotImplemented(
                instruction,
            )),

            // Illegal opcodes: 0xD3, 0xDB, 0xDD, 0xE3, 0xE4, 0xEB, 0xEC, 0xED, 0xF4, 0xFC, 0xFD
            _ => Err(InstructionHandelingError::UnknownOpCode(instruction)),
        }
    }
}

pub struct Cpu<MB: MemoryBus> {
    is_halting: bool,
    pub(super) cycle_counter: u64,
    pub(super) registers: Registers,
    pub(super) memory_bus: MB,
    type0_instruction_handler: Type0InstructionHandler,
    type1_instruction_handler: Type1InstructionHandler,
    type2_instruction_handler: Type2InstructionHandler,
    type3_instruction_handler: Type3InstructionHandler,
}

impl<MB: MemoryBus + Debug> Debug for Cpu<MB> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(
            f,
            "========== CPU ==========\n===== Registers =====\n{:?}\n===== Memory Bus =====\n{:?}",
            self.registers, self.memory_bus
        )
    }
}

impl<MB: MemoryBus> Cpu<MB> {
    pub fn new(memory_bus: MB) -> Cpu<MB> {
        Cpu {
            is_halting: false,
            cycle_counter: 0,
            registers: Registers::default(),
            memory_bus,
            type0_instruction_handler: Type0InstructionHandler::default(),
            type1_instruction_handler: Type1InstructionHandler::default(),
            type2_instruction_handler: Type2InstructionHandler::default(),
            type3_instruction_handler: Type3InstructionHandler::default(),
        }
    }
    fn handle_instruction(&mut self, instruction: u8) -> Result<(), InstructionHandelingError> {
        let op_type: u8 = instruction >> 6;
        match op_type {
            0b00 => self.type0_instruction_handler.handle_instruction(
                instruction,
                &mut self.cycle_counter,
                &mut self.registers,
            ),

            0b01 => self.type1_instruction_handler.handle_instruction(
                instruction,
                &mut self.cycle_counter,
                &mut self.registers,
                &mut self.memory_bus,
                &mut self.is_halting,
            ),

            0b10 => self.type2_instruction_handler.handle_instruction(
                instruction,
                &mut self.cycle_counter,
                &mut self.registers,
                &self.memory_bus,
            ),

            0b11 => self.type3_instruction_handler.handle_instruction(
                instruction,
                &mut self.cycle_counter,
                &mut self.registers,
                &mut self.memory_bus,
            ),
            _ => Err(InstructionHandelingError::UnknownOpType(op_type)),
        }
    }

    pub(super) fn step(&mut self) -> Result<(), InstructionHandelingError> {
        let current_instruction: u8 = self.memory_bus.read_byte(self.registers.pc);
        self.registers.pc = self.registers.pc.wrapping_add(1);
        self.handle_instruction(current_instruction)
    }

    pub fn run(&mut self) -> Result<(), InstructionHandelingError> {
        loop {
            // TODO Change when interrupts are done
            if self.is_halting {
                return Ok(());
            }

            self.step()?
        }
    }
}
