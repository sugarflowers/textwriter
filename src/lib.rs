use binaryfile::BinaryWriter;
use sjis::encode;
use anyhow::Result;

pub struct TextWriter {
    pub writer: BinaryWriter,
}

impl TextWriter {

    pub fn create(filename: &str) -> Result<Self> {
        Ok(Self {
            writer: BinaryWriter::new(filename)?,
        })
    }

    #[allow(dead_code)]
    pub fn write(&mut self, text: &str) -> Result<()> {
        let bytes = text.as_bytes().to_vec();   
        self.writer.write(&bytes)?;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn write_sjis(&mut self, text: &str) -> Result<()> {
        let bytes = encode(text);
        self.writer.write(&bytes)?;
        Ok(())
    }
}

/*
    let mut tw = textwriter::TextWriter::create("test.csv")?;
    tw.write_sjis("こんにちは世界")?;
*/


