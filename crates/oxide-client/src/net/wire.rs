//! Java big-endian primitives and protocol 14 UTF-16 strings.
use std::io::{self, Read, Write};
macro_rules! reader {
    ($name:ident,$ty:ty,$n:expr) => {
        fn $name(&mut self) -> io::Result<$ty> {
            let mut b = [0; $n];
            self.read_exact(&mut b)?;
            Ok(<$ty>::from_be_bytes(b))
        }
    };
}
pub trait ReadJavaExt: Read {
    reader!(read_java_byte, i8, 1);
    reader!(read_java_short, i16, 2);
    reader!(read_java_int, i32, 4);
    reader!(read_java_long, i64, 8);
    reader!(read_java_float, f32, 4);
    reader!(read_java_double, f64, 8);
    fn read_java_boolean(&mut self) -> io::Result<bool> {
        Ok(self.read_java_byte()? != 0)
    }
    fn read_java_string16(&mut self, limit: usize) -> io::Result<String> {
        let n = self.read_java_short()?;
        if n < 0 || n as usize > limit {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid UTF-16 string length",
            ));
        }
        let units = (0..n)
            .map(|_| self.read_java_short().map(|v| v as u16))
            .collect::<io::Result<Vec<_>>>()?;
        // Java accepts unpaired surrogates (e.g. in offline-mode usernames); never disconnect on them.
        Ok(String::from_utf16_lossy(&units))
    }
}
impl<R: Read + ?Sized> ReadJavaExt for R {}
macro_rules! writer {
    ($name:ident,$ty:ty) => {
        fn $name(&mut self, v: $ty) -> io::Result<()> {
            self.write_all(&v.to_be_bytes())
        }
    };
}
pub trait WriteJavaExt: Write {
    writer!(write_java_byte, i8);
    writer!(write_java_int, i32);
    writer!(write_java_long, i64);
    writer!(write_java_float, f32);
    writer!(write_java_double, f64);
    fn write_java_string16(&mut self, v: &str) -> io::Result<()> {
        let units: Vec<_> = v.encode_utf16().collect();
        if units.len() > 32767 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "String too long",
            ));
        }
        self.write_all(&(units.len() as i16).to_be_bytes())?;
        for unit in units {
            self.write_all(&unit.to_be_bytes())?;
        }
        Ok(())
    }
}
impl<W: Write + ?Sized> WriteJavaExt for W {}

#[cfg(test)]
mod tests;
