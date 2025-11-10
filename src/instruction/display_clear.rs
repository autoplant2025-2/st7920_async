use crate::instruction::Instruction;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct DisplayClear;

impl Into<u8> for DisplayClear {
	fn into(self) -> u8 {
		0b00000001
	}
}

impl Instruction for DisplayClear {
	const DELAY_NS: u32 = 2000_000;
	const EXTENDED: bool = false;
}