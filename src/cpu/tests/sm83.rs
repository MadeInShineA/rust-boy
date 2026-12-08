mod sm83 {
    use std::{env, fs};

    use serde::Deserialize;

    use crate::{
        cpu::{
            cpu::Cpu, errors::InstructionHandelingError::InstructionNotImplemented,
            registers::Registers,
        },
        memory_bus::{FlatMemoryBus, MemoryBus},
    };

    #[derive(Deserialize)]
    struct RamEntry(
        /// Address
        u16,
        /// Value
        u8,
    );

    #[derive(Deserialize)]
    struct CpuState {
        #[serde(flatten)]
        registers: Registers,
        ime: u8,
        ie: Option<u8>,
        ram: Vec<RamEntry>,
    }

    impl CpuState {
        // TODO Handle ime and ie
        fn to_cpu(&self) -> Cpu<FlatMemoryBus> {
            let mut flat_memory = FlatMemoryBus::default();

            for &RamEntry(address, byte) in &self.ram {
                flat_memory.write_byte(address, byte);
            }

            let mut cpu = Cpu::new(flat_memory);

            cpu.registers = self.registers.clone();

            cpu
        }
    }

    #[derive(Deserialize)]
    struct CpuCycle(
        /// Address
        u16,
        ///  Value
        Option<u8>,
        /// Pins
        String,
    );

    #[derive(Deserialize)]
    struct CpuInstructionTest {
        name: String,

        #[serde(rename = "initial")]
        initial_state: CpuState,

        #[serde(rename = "final")]
        final_state: CpuState,
        cycles: Vec<CpuCycle>,
    }

    impl CpuInstructionTest {
        // TODO Check the CpuCycles in more details
        fn assert_matches(&self, cpu: &Cpu<FlatMemoryBus>) {
            let test_name = &self.name;

            assert_eq!(
                self.final_state.registers, cpu.registers,
                "{test_name}: registers differ (left: expected, right: actual)"
            );

            for &RamEntry(address, value) in &self.final_state.ram {
                let cpu_memory_value = cpu.memory_bus.read_byte(address);

                assert_eq!(
                    value, cpu_memory_value,
                    "{test_name}: memory at {address:#06X} differs (expected {value:#04X}, got {cpu_memory_value:#04X})"
                );
            }

            assert_eq!(
                self.cycles.len() as u64,
                cpu.cycle_counter,
                "{test_name}: cycle counter differ (left: expected, right: actual)"
            );
        }
    }

    fn test_sm83_file(sm83_test_file_path_str: &str) {
        let cpu_instruction_tests: Vec<CpuInstructionTest> =
            serde_json::from_str(&fs::read_to_string(sm83_test_file_path_str).unwrap()).unwrap();

        // RUST_BOY_PASS_NOT_IMPLEMENTED=1 makes not implemented instructions pass instead of fail
        let pass_not_implemented: bool =
            env::var("RUST_BOY_PASS_NOT_IMPLEMENTED").is_ok_and(|value| value == "1");

        for cpu_instruction_test in cpu_instruction_tests {
            let mut cpu = cpu_instruction_test.initial_state.to_cpu();

            match cpu.step() {
                Ok(()) => cpu_instruction_test.assert_matches(&cpu),
                Err(error) => {
                    assert!(
                        pass_not_implemented && matches!(error, InstructionNotImplemented(_)),
                        "Unexpected error: {error:?} (set RUST_BOY_PASS_NOT_IMPLEMENTED=1 to make not implemented errors pass)"
                    );

                    return;
                }
            }
        }
    }

    macro_rules! create_sm83_test {
        ($test_name: ident, $file_path_str: expr) => {
            #[test]
            fn $test_name() {
                test_sm83_file($file_path_str)
            }
        };
    }
    include!(concat!(env!("OUT_DIR"), "/sm83_tests.rs"));
}
