use crate::instruction::Instruction;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct DisplayControl {
	pub display: bool,
	pub cursor: bool,
	pub blink: bool,
}

impl Into<u8> for DisplayControl {
	fn into(self) -> u8 {
		0b00001000 |
			((self.display as u8) << 2) |
			((self.cursor as u8) << 1) |
			((self.cursor as u8) << 0)
	}
}

impl Instruction for DisplayControl {
	const DELAY_NS: u32 = 200_000;
	const EXTENDED: bool = false;
}