// Host only. One warm-up tour, then one sample per update, in probe order.
use super::*;
use std::{fs::File, io::Write, time::Instant};

const INDEX: [u32; 213] = include!(concat!(env!("ART"), "/index.rs"));
const BYTES: &[u8] = include_bytes!(concat!(env!("ART"), "/scenes.bin"));
#[repr(align(4))]
struct Aligned([u8; BYTES.len()]);
static TABLES: Aligned = Aligned(*include_bytes!(concat!(env!("ART"), "/scenes.bin")));

#[no_mangle]
unsafe extern "C" fn update(_: *mut core::ffi::c_void) -> i32 {
    static mut N: usize = 0;
    static mut TIMES: [u64; INDEX.len()] = [0; INDEX.len()];
    let i = N % INDEX.len();
    if N == INDEX.len() * 2 {
        return 0;
    }
    let start = Instant::now();
    draw(TABLES.0.as_ptr(), INDEX[i]);
    TIMES[i] = start.elapsed().as_nanos() as u64;
    if N >= INDEX.len() {
        use std::fs::OpenOptions;
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(i == 0)
            .append(i != 0)
            .open(concat!(env!("ART"), "/frames.bin"))
            .unwrap();
        file.write_all(&*core::ptr::addr_of!(picture::FRAME))
            .unwrap();
    }
    N += 1;
    if N == INDEX.len() * 2 {
        let mut file = File::create(concat!(env!("ART"), "/ns.txt")).unwrap();
        for value in TIMES {
            writeln!(file, "{value}").unwrap();
        }
    }
    1
}
