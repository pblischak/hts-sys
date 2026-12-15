//! Exercises actual linking of the compiled htslib C sources against their
//! native dependencies (zlib, bzip2, lzma, curl, and on mingw-w64/MSYS2,
//! the regex shim). hts-sys has no other tests, so without this, a build
//! that merely compiles (cc::Build archives object files without resolving
//! symbols) can still fail to *link* once something actually references
//! those symbols -- as happened with both the regex and curl native-link
//! ordering bugs on Windows.

use hts_sys::*;
use std::ffi::CString;

#[test]
fn hts_open_reads_embedded_sam_record() {
    let sam = "@HD\tVN:1.6\tSO:unsorted\n\
               @SQ\tSN:chr1\tLN:248956422\n\
               read1\t4\t*\t0\t0\t*\t*\t0\t0\tACGT\tIIII\n";
    let url = CString::new(format!("data:,{}", sam)).unwrap();
    let mode = CString::new("r").unwrap();

    unsafe {
        let fp = hts_open(url.as_ptr(), mode.as_ptr());
        assert!(!fp.is_null(), "hts_open failed to open embedded SAM data");

        let hdr = sam_hdr_read(fp);
        assert!(!hdr.is_null(), "sam_hdr_read failed");

        let b = bam_init1();
        assert!(!b.is_null());
        let ret = sam_read1(fp, hdr, b);
        assert!(
            ret >= 0,
            "sam_read1 failed to read the embedded record: {}",
            ret
        );

        bam_destroy1(b);
        sam_hdr_destroy(hdr);
        hts_close(fp);
    }
}
