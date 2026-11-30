//! Lazily acquired OS clipboard, retained for the lifetime of the application.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub struct Clipboard(Option<arboard::Clipboard>);
#[cfg(not(target_arch = "wasm32"))]
impl Clipboard {
    fn get(&mut self) -> Result<&mut arboard::Clipboard, arboard::Error> {
        if self.0.is_none() {
            self.0 = Some(arboard::Clipboard::new()?);
        }
        Ok(self.0.as_mut().unwrap())
    }
    pub fn read(&mut self) -> Result<String, arboard::Error> {
        self.get()?.get_text()
    }
    pub fn write(&mut self, text: String) -> Result<(), arboard::Error> {
        self.get()?.set_text(text)
    }
}

/// The browser only reads its clipboard asynchronously and with permission, so the web
/// build keeps text copied in the game for pasting in the game.
#[cfg(target_arch = "wasm32")]
#[derive(Default)]
pub struct Clipboard(String);
#[cfg(target_arch = "wasm32")]
impl Clipboard {
    pub fn read(&mut self) -> Result<String, std::convert::Infallible> {
        Ok(self.0.clone())
    }
    pub fn write(&mut self, text: String) -> Result<(), std::convert::Infallible> {
        self.0 = text;
        Ok(())
    }
}
