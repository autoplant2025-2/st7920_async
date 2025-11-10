use crate::instruction::Instruction;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct FunctionSet {
	pub dl: bool,
	pub re: bool,
}
impl Into<u8> for FunctionSet {
	fn into(self) -> u8 {
		0b00100000
			| ((self.dl as u8) << 4)
			| ((self.re as u8) << 2)
	}
}
impl Instruction for FunctionSet {
	const DELAY_NS: u32 = 200_000;
	const EXTENDED: bool = false;
}