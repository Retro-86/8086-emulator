#[derive(Debug)]
pub struct MonochromeDisplayAdapter {}

impl MonochromeDisplayAdapter {
    pub fn write(&mut self, port: u16, value: u8) {}
}

#[derive(Debug)]
pub struct ColorGraphicsAdapter {}

impl ColorGraphicsAdapter {
    pub fn write(&mut self, port: u16, value: u8) {}
}

#[derive(Debug)]
pub struct VideoGraphicsArrayAdapter {}

impl VideoGraphicsArrayAdapter {
    pub fn write(&mut self, port: u16, value: u8) {}
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdapterKind {
    Monochrome = 1,
    Colored = 2,
    Vga = 3,
}

impl TryFrom<u8> for AdapterKind {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Monochrome),
            2 => Ok(Self::Colored),
            3 => Ok(Self::Vga),
            _ => Err(()),
        }
    }
}

#[derive(Debug)]
pub enum Adapter {
    Monochrome(MonochromeDisplayAdapter),
    Colored(ColorGraphicsAdapter),
    Vga(VideoGraphicsArrayAdapter),
}

impl Adapter {
    pub fn new(kind: AdapterKind) -> Self {
        match kind {
            AdapterKind::Monochrome => Self::Monochrome(MonochromeDisplayAdapter {}),
            AdapterKind::Colored => Self::Colored(ColorGraphicsAdapter {}),
            AdapterKind::Vga => Self::Vga(VideoGraphicsArrayAdapter {}),
        }
    }
}

#[derive(Debug)]
pub struct VideoAdapter {
    adapter: Adapter,
}

impl VideoAdapter {
    pub fn new(adapter: AdapterKind) -> Self {
        Self {
            adapter: Adapter::new(adapter),
        }
    }

    pub fn change_adapter(&mut self, adapter_kind: AdapterKind) {
        self.adapter = Adapter::new(adapter_kind);
    }
}

impl VideoAdapter {
    pub fn write(&mut self, port: u16, value: u8) {
        match &mut self.adapter {
            Adapter::Monochrome(adapter) => adapter.write(port, value),
            Adapter::Colored(adapter) => adapter.write(port, value),
            Adapter::Vga(adapter) => adapter.write(port, value),
        }
    }

    pub fn read(&self, port: u16) -> u8 {
        todo!()
    }
}
