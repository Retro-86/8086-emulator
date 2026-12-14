use std::fmt;

pub struct Serial {
    output_handler: Box<dyn FnMut(u8) + Send>,
}

impl Serial {
    pub fn new() -> Self {
        Self::with_output_handler(|_| {})
    }

    pub fn with_output_handler(
        handler: impl FnMut(u8) + Send + 'static,
    ) -> Self {
        Self {
            output_handler: Box::new(handler),
        }
    }

    #[inline]
    pub fn write(&mut self, value: u8) {
        (self.output_handler)(value);
    }
}

impl fmt::Debug for Serial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Serial")
            .finish_non_exhaustive()
    }
}