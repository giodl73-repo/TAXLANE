use std::io::{self, Read, Write};
fn main() {
    let mut input = io::stdin().lock();
    let mut output = io::BufWriter::new(io::stdout().lock());
    loop {
        let mut count = [0u8; 4];
        match input.read_exact(&mut count) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => break,
            Err(e) => panic!("{e}"),
        };
        let length = u32::from_le_bytes(count) as usize;
        assert!(length <= 65_536, "bounded test input");
        let mut bytes = vec![0; length];
        input.read_exact(&mut bytes).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        writeln!(output, "{}", lifeline::browser::response(text)).unwrap();
    }
}
