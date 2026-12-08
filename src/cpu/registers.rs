use std::fmt;

use crate::memory_bus::MemoryBus;

pub(super) enum Flags {
    C = 0b00010000, // Carry flag (bit 7 or 15)
    H = 0b00100000, // Half carry flag (bit 3 or 11)
    N = 0b01000000, // Substraction flag
    Z = 0b10000000, // Zero flag
}

#[cfg_attr(test, derive(serde::Deserialize, PartialEq, Clone))]
pub(super) struct Registers {
    pub(super) sp: u16,
    pub(super) pc: u16,
    pub(super) a: u8,
    pub(super) b: u8,
    pub(super) c: u8,
    pub(super) d: u8,
    pub(super) e: u8,
    pub(super) f: u8,
    pub(super) h: u8,
    pub(super) l: u8,
}

impl Default for Registers {
    fn default() -> Self {
        Self {
            a: 0,
            f: 0,
            b: 0,
            c: 0,
            d: 0,
            e: 0,
            h: 0,
            l: 0,
            sp: 0xFFFE, // Stack starts at the top of HRAM
            pc: 0,
        }
    }
}

impl fmt::Debug for Registers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "AF:  {:02X} {:08b}\nBC:  {:02X} {:02X}\nDE:  {:02X} {:02X}\nHL:  {:02X} {:02X}\nSP:  {:04X}\nPC:  {:04X}",
            self.a, self.f, self.b, self.c, self.d, self.e, self.h, self.l, self.sp, self.pc
        )
    }
}

impl Registers {
    pub(super) fn get_hl_value(&self) -> u16 {
        ((self.h as u16) << 8) | self.l as u16
    }

    pub(super) fn get_r8_register_value(
        &self,
        register_bits: u8,
        memory: &impl MemoryBus,
    ) -> (u8, bool) {
        let was_hl_loaded: bool = register_bits == 0b110;
        let register_value: u8 = match register_bits {
            0b000 => self.b,
            0b001 => self.c,
            0b010 => self.d,
            0b011 => self.e,
            0b100 => self.h,
            0b101 => self.l,
            0b110 => {
                // Loading the value at memory address [hl]
                let memory_address: u16 = self.get_hl_value();
                memory.read_byte(memory_address)
            }
            0b111 => self.a,
            _ => panic!("Invalid register"),
        };
        (register_value, was_hl_loaded)
    }

    pub(super) fn set_r8_register_value(
        &mut self,
        register_bits: u8,
        value: u8,
        memory: &mut impl MemoryBus,
    ) {
        match register_bits {
            0b000 => self.b = value,
            0b001 => self.c = value,
            0b010 => self.d = value,
            0b011 => self.e = value,
            0b100 => self.h = value,
            0b101 => self.l = value,
            0b110 => {
                let memory_address: u16 = self.get_hl_value();
                memory.write_byte(memory_address, value);
            }
            0b111 => self.a = value,
            _ => panic!("Invalid register"),
        }
    }

    // TODO: Return value as u16 or direcly msb / lsb ?
    pub(super) fn get_r16_register_value(&self, register_bits: u8) -> u16 {
        match register_bits {
            0b00 => ((self.b as u16) << 8) | self.c as u16, // BC
            0b01 => ((self.d as u16) << 8) | self.e as u16, // DE
            0b10 => ((self.h as u16) << 8) | self.l as u16, // HL
            0b11 => self.sp,
            _ => panic!("Invalid register"),
        }
    }

    // TODO: Pass value as u16 or direcly msb / lsb ?
    pub(super) fn set_r16_register_value(&mut self, register_bits: u8, value: u16) {
        let value_lsb: u8 = (value & 0b0000000011111111) as u8;
        let value_msb: u8 = ((value & 0b1111111100000000) >> 8) as u8;
        match register_bits {
            0b00 => {
                // BC
                self.b = value_msb;
                self.c = value_lsb
            }
            0b01 => {
                // DE
                self.d = value_msb;
                self.e = value_lsb
            }
            0b10 => {
                // HL
                self.h = value_msb;
                self.l = value_lsb
            }
            0b11 => {
                // SP
                self.sp = value;
            }
            _ => panic!("Invalid register"),
        }
    }

    pub(super) fn get_r16_register_stack_value(&self, register_bits: u8) -> u16 {
        match register_bits {
            0b00 => ((self.b as u16) << 8) | self.c as u16, // BC
            0b01 => ((self.d as u16) << 8) | self.e as u16, // DE
            0b10 => ((self.h as u16) << 8) | self.l as u16, // HL
            0b11 => ((self.a as u16) << 8) | self.f as u16, // AF
            _ => panic!("Invalid register"),
        }
    }

    pub(super) fn set_r16_register_stack_value(&mut self, register_bits: u8, value: u16) {
        let value_lsb: u8 = (value & 0b0000000011111111) as u8;
        let value_msb: u8 = ((value & 0b1111111100000000) >> 8) as u8;
        match register_bits {
            0b00 => {
                // BC
                self.b = value_msb;
                self.c = value_lsb
            }
            0b01 => {
                // DE
                self.d = value_msb;
                self.e = value_lsb
            }
            0b10 => {
                // HL
                self.h = value_msb;
                self.l = value_lsb
            }
            0b11 => {
                // AF
                self.a = value_msb;
                self.f = value_lsb & 0b11110000
            }
            _ => panic!("Invalid register"),
        }
    }

    // TODO: getter and setter for r16_register_memory_value

    pub(super) fn set_add_flags(&mut self, old_value: u8, operand: u8, carry_value: u8) {
        self.f = 0b00000000;

        let new_value: u8 = old_value.wrapping_add(operand).wrapping_add(carry_value);
        if new_value == 0 {
            self.f |= Flags::Z as u8
        }

        let old_value_lsb: u8 = old_value & 0b00001111;
        let operand_lsb: u8 = operand & 0b00001111;

        if old_value_lsb + operand_lsb + carry_value > 0b00001111 {
            self.f |= Flags::H as u8
        }

        if old_value as u16 + operand as u16 + carry_value as u16 > 0b11111111 {
            self.f |= Flags::C as u8
        }
    }

    pub(super) fn set_sub_flags(&mut self, old_value: u8, operand: u8, carry_value: u8) {
        self.f = 0b00000000;

        self.f |= Flags::N as u8;

        let new_value: u8 = old_value.wrapping_sub(operand).wrapping_sub(carry_value);
        if new_value == 0 {
            self.f |= Flags::Z as u8
        }

        let old_value_lsb: u8 = old_value & 0b00001111;
        let operand_lsb: u8 = operand & 0b00001111;

        if old_value_lsb < operand_lsb + carry_value {
            self.f |= Flags::H as u8
        }

        if (old_value as u16) < operand as u16 + carry_value as u16 {
            self.f |= Flags::C as u8
        }
    }

    pub(super) fn set_logical_flags(&mut self, new_value: u8, is_and: bool) {
        self.f = 0b00000000;

        if new_value == 0 {
            self.f |= Flags::Z as u8
        }

        if is_and {
            self.f |= Flags::H as u8
        }
    }

    pub(super) fn should_execute(&self, condition_bits: u8) -> bool {
        match condition_bits {
            0b00 => (self.f & Flags::Z as u8) == 0, // NZ
            0b01 => (self.f & Flags::Z as u8) != 0, // Z
            0b10 => (self.f & Flags::C as u8) == 0, // NC
            0b11 => (self.f & Flags::C as u8) != 0, // C
            _ => panic!("Invalid condition bits"),
        }
    }
}
