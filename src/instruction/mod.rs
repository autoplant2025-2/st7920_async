mod display_clear;
mod return_home;
mod entry_mode_set;
mod shift_control;
mod function_set;
mod display_control;

pub use display_clear::*;
pub use return_home::*;
pub use entry_mode_set::*;
pub use shift_control::*;
pub use function_set::*;
pub use display_control::*;

pub trait Instruction: Into<u8> + Copy {
	const DELAY_NS: u32 = 100_000;
	const EXTENDED: bool;

	fn spi(self) -> [u8; 3] {
		[
			0b11111000,
			self.into() & 0b11110000,
			self.into() << 4
		]
	}
}

//below is llm code......

// 1. Standby
// 코드: 0b00000001
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Standby;

impl Into<u8> for Standby {
	fn into(self) -> u8 {
		0b00000001
	}
}

impl Instruction for Standby {
	const DELAY_NS: u32 = 200_000;
	const EXTENDED: bool = true;
}

// 2. Scroll or RAM Address Select
// 코드: 0b0000001(SR)
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct ScrollOrRamAddressSelect {
	/// SR 비트 (true: vertical scroll, false: CGRAM address)
	pub sr: bool,
}

impl Into<u8> for ScrollOrRamAddressSelect {
	fn into(self) -> u8 {
		// 기본 비트: 0b00000010
		0b00000010 | (self.sr as u8)
	}
}

impl Instruction for ScrollOrRamAddressSelect {
	const DELAY_NS: u32 = 200_000;
	const EXTENDED: bool = true;
}


// 3. Reverse (by line)
// 코드: 0b000001(R1)(R0)
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Reverse {
	/// R1, R0 비트 (0-3 사이의 라인 선택)
	pub line: u8,
}

impl Into<u8> for Reverse {
	fn into(self) -> u8 {
		// 기본 비트: 0b00000100
		// line 값의 하위 2비트만 사용 (0b11로 마스킹)
		0b00000100 | (self.line & 0b11)
	}
}

impl Instruction for Reverse {
	const DELAY_NS: u32 = 200_000;
	const EXTENDED: bool = true;
}


// 4. Extended Function Set
// 코드: 0b0001(DL)0(G)(RE)
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct ExtendedFunctionSet {
	/// DL 비트 (true: 8-bit, false: 4-bit)
	pub dl: bool,
	/// G 비트 (true: graphic display ON, false: OFF)
	pub g: bool,
	/// RE 비트 (true: extended instruction, false: basic instruction)
	pub re: bool,
}

impl Into<u8> for ExtendedFunctionSet {
	fn into(self) -> u8 {
		// 기본 비트: 0b00100000
		// (X 비트는 0으로 설정)
		0b00100000
			| ((self.dl as u8) << 4) // DL은 4번 비트
			| ((self.re as u8) << 2)      // RE는 2번 비트
			| ((self.g as u8) << 1)  // G는 1번 비트
	}
}

impl Instruction for ExtendedFunctionSet {
	const DELAY_NS: u32 = 200_000;
	const EXTENDED: bool = true;
}

// 5. Set Scroll Address
// 코드: 0b001(AC5)(AC4)(AC3)(AC2)(AC1)
// 참고: 표의 Description에는 AC5-AC0 (6비트)로 명시되어 있으나,
// 명령어 비트(DB4-DB0)에는 5비트(AC5-AC1)만 할당되어 있습니다.
// 이 구현은 표의 비트 레이아웃을 따릅니다.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct SetScrollAddress {
	/// 주소 비트 (AC5-AC1에 해당하는 5비트 값)
	pub address: u8,
}

impl Into<u8> for SetScrollAddress {
	fn into(self) -> u8 {
		// 기본 비트: 0b00100000
		// address 값의 하위 5비트만 사용 (0b00011111로 마스킹)
		0b00100000 | (self.address & 0b00011111)
	}
}

impl Instruction for SetScrollAddress {
	const DELAY_NS: u32 = 200_000;
	const EXTENDED: bool = true;
}


// 6. Set Graphic Display RAM Address
// 코드: 0b010(AC5)(AC4)(AC3)(AC2)(AC1)
// 참고: Set Scroll Address와 마찬가지로 5비트 주소(AC5-AC1)를 설정합니다.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct SetGraphicDisplayRamAddress {
	/// 주소 비트 (AC5-AC1에 해당하는 5비트 값)
	pub address: u8,
}

impl Into<u8> for SetGraphicDisplayRamAddress {
	fn into(self) -> u8 {
		// 기본 비트: 0b10000000
		// address 값의 하위 5비트만 사용 (0b00011111로 마스킹)
		0b10000000 | (self.address & 0b00011111)
	}
}

impl Instruction for SetGraphicDisplayRamAddress {
	const DELAY_NS: u32 = 200_000;
	const EXTENDED: bool = true;
}