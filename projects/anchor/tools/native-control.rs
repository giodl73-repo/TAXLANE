//! Test-only binary framing around the unchanged three original adapters.
use std::io::{self, Read, Write};

fn main() {
    let mut input = io::stdin().lock();
    let mut output = io::BufWriter::new(io::stdout().lock());
    loop {
        let mut kind = [0_u8];
        if input.read(&mut kind).unwrap() == 0 {
            break;
        }
        let mut size = [0_u8; 4];
        input.read_exact(&mut size).unwrap();
        let length = u32::from_le_bytes(size) as usize;
        assert!(length <= 70_000, "test transport bound");
        let mut bytes = vec![0; length];
        input.read_exact(&mut bytes).unwrap();
        let text = std::str::from_utf8(&bytes).unwrap();
        let result = match kind[0] {
            0 => anchor_web::assess_service(text),
            1 => anchor_web::assess_adequacy(text),
            2 => anchor_web::explore_source(text),
            _ => panic!("unknown test operation"),
        };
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
