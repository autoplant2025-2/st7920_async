use crate::instruction::Instruction;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct EntryModeSet {
	pub address_counter_control: bool,
	pub display_shift_control: bool,
}

impl Into<u8> for EntryModeSet {
	fn into(self) -> u8 {
		0b00000100 |
			((self.address_counter_control as u8) << 1) |
			(self.display_shift_control as u8)
	}
}

impl Instruction for EntryModeSet {
	const DELAY_NS: u32 = 200_000;
	const EXTENDED: bool = false;
}