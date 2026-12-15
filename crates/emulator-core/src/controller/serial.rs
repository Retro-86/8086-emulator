use std::{fmt, io};
use std::io::Write;

pub struct Serial {
    output_handler: Box<dyn FnMut(u8) + Send>,
}

impl Serial {
    pub fn new() -> Self {
        Self::with_output_handler(|_| {})
    }

    pub fn with_output_handler(handler: impl FnMut(u8) + Send + 'static) -> Self {
        Self {
            output_handler: Box::new(handler),
        }
    }

    #[inline]
    pub fn write(&mut self, value: u8) {
        (self.output_handler)(value);

        if cfg!(debug_assertions) {
            let mut stdout = io::stdout().lock();

            stdout.write_all(&[value]).expect("serial write failed");
            stdout.flush().expect("serial flush failed");
        }
    }
}

impl fmt::Debug for Serial {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Serial").finish_non_exhaustive()
    }
}
