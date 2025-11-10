#![no_std]
use core::ops::{Index, IndexMut};
use bytemuck::NoUninit;
use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::spi::SpiDevice;
use crate::instruction::{DisplayClear, DisplayControl, EntryModeSet, ExtendedFunctionSet, FunctionSet, Instruction, SetGraphicDisplayRamAddress};

pub mod instruction;
mod half_bus;

pub use half_bus::*;

//pub use half_bus::*;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct St7920SpiGdRam<D: SpiDevice, DELAY: DelayNs> {
	dev: D,
	delay: DELAY
}

impl<D: SpiDevice, DELAY: DelayNs> St7920SpiGdRam<D, DELAY> {
	pub async fn new(device: D, delay: DELAY) -> Result<Self, D::Error> {
		let mut r = Self {
			dev: device,
			delay
		};
		r.init().await?;
		Ok(r)
	}

	async fn run_instruction<I: Instruction>(
		&mut self,
		instruction: I
	) -> Result<(), D::Error> {
		// self.dev.transaction(&mut [
		// 	Operation::Write(&instruction.spi()),
		// 	Operation::DelayNs(I::DELAY_NS)
		// ]).await
		self.dev.write(&instruction.spi()).await?;
		self.delay.delay_ns(I::DELAY_NS).await;
		Ok(())
	}

	pub async fn init(&mut self) -> Result<(), D::Error> {
		self.run_instruction(FunctionSet {
			dl: true,
			re: false,
		}).await?;
		self.run_instruction(DisplayControl {
			display: true,
			cursor: false,
			blink: false,
		}).await?;
		self.run_instruction(EntryModeSet {
			address_counter_control: true,
			display_shift_control: false,
		}).await?;
		self.run_instruction(ExtendedFunctionSet {
			dl: true,
			g: false,
			re: true,
		}).await?;
		self.run_instruction(ExtendedFunctionSet {
			dl: true,
			g: true,
			re: true,
		}).await?;
		// for now on runs forever extended instruction set
		Ok(())
	}

	pub async fn write_screen<
		const COLS: usize,
		const ROWS: usize,
		const X: usize,
		const Y: usize,
	>(&mut self, screen: &SpiScreenBuffer<COLS, ROWS, X, Y>) -> Result<(), D::Error>{
		self.dev.write(bytemuck::bytes_of(screen)).await?;
		Ok(())
	}

	pub async fn set_address(&mut self, x: u8, y: u8) -> Result<(), D::Error> {
		self.run_instruction(SetGraphicDisplayRamAddress {
			address: y,
		}).await?;
		self.run_instruction(SetGraphicDisplayRamAddress {
			address: x,
		}).await
	}

	pub async fn write(&mut self, pixel16: u16) -> Result<(), D::Error> {
		self.dev.write(&[
			0b11111010,
			(pixel16 & 0xf0) as u8,
			(pixel16 << 4 & 0xf0) as u8
		]).await?;
		self.dev.write(&[
			0b11111010,
			(pixel16 & 0xf0) as u8,
			(pixel16 << 4 & 0xf0) as u8
		]).await
	}

	pub async fn clear(&mut self) -> Result<(), D::Error> {
		self.run_instruction(DisplayClear).await
	}


}

#[derive(Clone, Copy, PartialEq, Eq, Debug, NoUninit)]
#[repr(C)]
pub struct SpiPixel8 {
	header: u8,
	high: u8,
	low: u8,
}

impl SpiPixel8 {
	pub fn new(high: u8, low: u8) -> Self {
		Self {
			header: 0b11111010,
			high: high << 4,
			low: low << 4
		}
	}
	pub fn high(&mut self, high: u8) {
		self.high = high << 4;
	}
	pub fn low(&mut self, high: u8) {
		self.high = high << 4;
	}
}

impl Default for SpiPixel8 {
	fn default() -> Self {
		Self::new(0, 0)
	}
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, NoUninit)]
#[repr(C)]
pub struct SpiPixel16(pub SpiPixel8, pub SpiPixel8);


/// type supposed to represent gdram space, may not match screen pixels
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(C)]
pub struct SpiScreenBuffer<
	const COLS: usize,
	const ROWS: usize,
	const X: usize = 0,
	const Y: usize = 0
> {
	lines: [([u8; 3], [u8; 3], [SpiPixel16; COLS]); ROWS]
}

unsafe impl<
	const COLS: usize,
	const ROWS: usize,
	const X: usize,
	const Y: usize
> NoUninit for SpiScreenBuffer<COLS, ROWS, X, Y>{}

impl<
	const COLS: usize,
	const ROWS: usize,
	const X: usize,
	const Y: usize
> Default for SpiScreenBuffer<COLS, ROWS, X, Y> {
	fn default() -> Self {
		let mut y = Y..;
		SpiScreenBuffer {
			lines: [(); ROWS].map(|_| (
				SetGraphicDisplayRamAddress {
					address: y.next().unwrap() as u8,
				}.spi(),
				SetGraphicDisplayRamAddress {
					address: X as u8
				}.spi(),
				[SpiPixel16::default(); COLS]
			))
		}
	}
}

impl<
	const COLS: usize,
	const ROWS: usize,
	const X: usize,
	const Y: usize
> Index<usize> for SpiScreenBuffer<COLS, ROWS, X, Y> {
	type Output = [SpiPixel16; COLS];

	fn index(&self, index: usize) -> &Self::Output {
		&self.lines[index].2
	}
}

impl<
	const COLS: usize,
	const ROWS: usize,
	const X: usize,
	const Y: usize
> IndexMut<usize> for SpiScreenBuffer<COLS, ROWS, X, Y> {
	fn index_mut(&mut self, index: usize) -> &mut Self::Output {
		&mut self.lines[index].2
	}
}