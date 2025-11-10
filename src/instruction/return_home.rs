use crate::instruction::Instruction;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct ReturnHome;

impl Into<u8> for ReturnHome {
	fn into(self) -> u8 {
		0b00000010
	}
}

impl Instruction for ReturnHome {
	const DELAY_NS: u32 = 200_000;
	const EXTENDED: bool = false;
}