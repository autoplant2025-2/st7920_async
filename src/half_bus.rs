use core::marker::PhantomData;
use embedded_hal::digital::{OutputPin, PinState};
use embedded_hal_async::delay::DelayNs;
use crate::instruction::{DisplayControl, EntryModeSet, ExtendedFunctionSet, FunctionSet, Instruction, SetGraphicDisplayRamAddress};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct St7920HalfBusGdRam<
	ERROR: From<RS::Error> + From<E::Error> + From<D4::Error> + From<D5::Error> + From<D6::Error> + From<D7::Error>,
	RS: OutputPin,
	E: OutputPin,
	D4: OutputPin,
	D5: OutputPin,
	D6: OutputPin,
	D7: OutputPin,
	DELAY: DelayNs,
> {
	rs: RS,
	e: E,
	d4: D4,
	d5: D5,
	d6: D6,
	d7: D7,
	delay: DELAY,
	_error: PhantomData<ERROR>
}

impl<
	ERROR: From<RS::Error> + From<E::Error> + From<D4::Error> + From<D5::Error> + From<D6::Error> + From<D7::Error>,
	RS: OutputPin,
	E: OutputPin,
	D4: OutputPin,
	D5: OutputPin,
	D6: OutputPin,
	D7: OutputPin,
	DELAY: DelayNs
> St7920HalfBusGdRam<ERROR, RS, E, D4, D5, D6, D7, DELAY> {
	pub async fn new(
		rs: RS,
		e: E,
		d4: D4,
		d5: D5,
		d6: D6,
		d7: D7,
		delay: DELAY
	) -> Result<Self, ERROR> {
		let mut r = Self {
			rs,
			e,
			d4,
			d5,
			d6,
			d7,
			delay,
			_error: PhantomData
		};
		r.init().await?;
		Ok(r)
	}

	async fn run_instruction<I: Instruction>(
		&mut self,
		instruction: I
	) -> Result<(), ERROR> {
		self.rs.set_low()?;
		let data: u8 = instruction.into();
		self.bus_send(data).await?;
		self.delay.delay_ns(1000000).await;
		Ok(())
	}

	async fn bus_send(&mut self, data: u8) -> Result<(), ERROR> {
		let mut bit = (0..8).rev();
		for _ in 0..2 {
			// cycle time 1800
			// setup time 40
			// e pulse time 160
			// hold time 20
			self.d7.set_state(PinState::from(data & (1 << bit.next().unwrap()) != 0))?;
			self.d6.set_state(PinState::from(data & (1 << bit.next().unwrap()) != 0))?;
			self.d5.set_state(PinState::from(data & (1 << bit.next().unwrap()) != 0))?;
			self.d4.set_state(PinState::from(data & (1 << bit.next().unwrap()) != 0))?;
			self.delay.delay_ns(9600).await;
			self.e.set_high()?;
			self.delay.delay_ns(9600).await;
			self.e.set_low()?;
			self.delay.delay_ns(9600).await;
		}

		Ok(())
	}

	async fn init(&mut self) -> Result<(), ERROR> {
		self.run_instruction(FunctionSet {
			dl: false,
			re: false,
		}).await?;
		self.run_instruction(EntryModeSet {
			address_counter_control: true,
			display_shift_control: false,
		}).await?;
		self.run_instruction(DisplayControl {
			display: true,
			cursor: false,
			blink: false,
		}).await?;
		self.run_instruction(FunctionSet {
			dl: false,
			re: true,
		}).await?;
		self.run_instruction(ExtendedFunctionSet {
			dl: false,
			g: true,
			re: true,
		}).await?;
		// for now on runs forever extended instruction set
		Ok(())
	}

	pub async fn set_address(&mut self, x: u8, y: u8) -> Result<(), ERROR> {
		self.run_instruction(SetGraphicDisplayRamAddress {
			address: y,
		}).await?;
		self.run_instruction(SetGraphicDisplayRamAddress {
			address: x,
		}).await
	}

	pub async fn write(&mut self, pixel16: u16) -> Result<(), ERROR> {
		self.rs.set_high()?;
		self.bus_send((pixel16 >> 8) as u8).await?;
		self.bus_send((pixel16 & 0xff) as u8).await
	}
}