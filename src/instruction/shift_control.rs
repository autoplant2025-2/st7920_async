use crate::instruction::Instruction;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct ShiftControl {
	pub sc: bool,
	pub rl: bool,
}

impl Into<u8> for ShiftControl {
	fn into(self) -> u8 {
		0b00010000 |
			((self.sc as u8) << 1) |
			(self.rl as u8)
	}
}

impl Instruction for ShiftControl {
	const DELAY_NS: u32 = 200_000;

	const EXTENDED: bool = false;
}