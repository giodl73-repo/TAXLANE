//! Test-only framing around the unchanged original browser evaluator.
use std::io::{self, Read, Write};
fn main() {
    let mut input = io::stdin().lock();
    let mut output = io::BufWriter::new(io::stdout().lock());
    loop {
        let mut size = [0_u8; 4];
        if input.read(&mut size[..1]).unwrap() == 0 {
            break;
        }
        input.read_exact(&mut size[1..]).unwrap();
        let length = u32::from_le_bytes(size) as usize;
        assert!(length <= 70_000, "test transport bound");
        let mut bytes = vec![0; length];
        input.read_exact(&mut bytes).unwrap();
        let result = covenant::browser::evaluate_tsv(std::str::from_utf8(&bytes).unwrap());
        let (status, value) = match result {
            Ok(value) => (0_u8, value),
            Err(error) => (1_u8, error),
        };
        output.write_all(&[status]).unwrap();
        output
            .write_all(&u32::try_from(value.len()).unwrap().to_le_bytes())
            .unwrap();
        output.write_all(value.as_bytes()).unwrap();
    }
}
