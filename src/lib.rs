#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(clippy::all)]
#![allow(improper_ctypes)]
//! This module exposes the raw [HTSlib](https://github.com/samtools/htslib) bindings for reading and writing
//! genomics file formats like SAM, BAM, CRAM, VCF, BCF and tabix.
//! Instead of using this crate directly, it is recommended to use [rust-htslib](https://docs.rs/rust-htslib)
//! instead, which has a more idiomatic and high-level API and builds on top of this crate.

#[cfg(feature = "bzip2")]
extern crate bzip2_sys;
#[cfg(feature = "curl")]
extern crate curl_sys;
#[cfg(feature = "libdeflate")]
extern crate libdeflate_sys;
extern crate libz_sys;
#[cfg(feature = "lzma")]
extern crate lzma_sys;

// include on-the-fly generated bindings
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

// TEMPORARY: forces sam.o (and its regcomp/regexec/regfree references) into
// the link, to verify the static regex linking actually resolves at link
// time on the mingw/GNU Windows target. Never executed; just referenced as
// a value so the linker can't drop the symbol. Revert after verifying.
#[cfg(test)]
#[test]
fn temp_probe_sam_o_links() {
    let _ptr = sam_read1
        as unsafe extern "C" fn(*mut samFile, *mut sam_hdr_t, *mut bam1_t) -> ::std::os::raw::c_int;
}
