//! math::matrix::inverse against Apple's Accelerate (LAPACK's dgetrf and
//! dgetri: LU with partial pivoting, then the inverse from it, tuned for the
//! machine's cores): the same matrices, each one's time and how far the two
//! answers differ. macOS only.
//!
//!     cargo run --release -p math --example accelerate

#[cfg(target_os = "macos")]
mod lapack {
    use std::os::raw::c_int;

    // LAPACK's Fortran interface as Accelerate exports it: column-major,
    // every argument by reference.
    #[link(name = "Accelerate", kind = "framework")]
    unsafe extern "C" {
        fn dgetrf_(m: *const c_int, n: *const c_int, a: *mut f64, lda: *const c_int, ipiv: *mut c_int, info: *mut c_int);
        fn dgetri_(n: *const c_int, a: *mut f64, lda: *const c_int, ipiv: *const c_int, work: *mut f64, lwork: *const c_int, info: *mut c_int);
    }

    /// `m`'s inverse by Accelerate, rows in and rows out; None if singular.
    pub fn inverse(m: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
        let k = m.len();
        let n = k as c_int;
        // Column-major: a[i + j k] is row i, column j.
        let mut a: Vec<f64> = (0..k * k).map(|x| m[x % k][x / k]).collect();
        let mut ipiv = vec![0 as c_int; k];
        let mut info = 0;
        unsafe { dgetrf_(&n, &n, a.as_mut_ptr(), &n, ipiv.as_mut_ptr(), &mut info) };
        if info != 0 { return None }
        let lwork = (64 * k).max(1) as c_int;
        let mut work = vec![0.0; lwork as usize];
        unsafe { dgetri_(&n, a.as_mut_ptr(), &n, ipiv.as_ptr(), work.as_mut_ptr(), &lwork, &mut info) };
        if info != 0 { return None }
        Some((0..k).map(|i| (0..k).map(|j| a[i + j * k]).collect()).collect())
    }
}

#[cfg(target_os = "macos")]
fn main() {
    use std::time::Instant;

    // A well-conditioned test matrix: diagonally dominant, entries from a
    // fixed linear congruential sequence (no dependency for randomness).
    fn matrix(k: usize, seed: u64) -> Vec<Vec<f64>> {
        let mut s = seed;
        let mut next = || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (s >> 11) as f64 / (1u64 << 53) as f64 - 0.5 };
        (0..k).map(|i| (0..k).map(|j| if i == j { k as f64 } else { next() }).collect()).collect()
    }

    println!("{:>5} {:>8} {:>14} {:>14} {:>8} {:>12}", "k", "reps", "math µs", "Accelerate µs", "ratio", "max |diff|");
    for k in [3, 6, 12, 30, 60, 120, 250, 500] {
        let m = matrix(k, k as u64);
        let reps = (2_000_000 / (k * k * k)).clamp(3, 20_000);
        let t = Instant::now();
        let mut ours = None;
        for _ in 0..reps { ours = std::hint::black_box(math::matrix::inverse(std::hint::black_box(&m))) }
        let ours_us = t.elapsed().as_secs_f64() * 1e6 / reps as f64;
        let t = Instant::now();
        let mut theirs = None;
        for _ in 0..reps { theirs = std::hint::black_box(lapack::inverse(std::hint::black_box(&m))) }
        let theirs_us = t.elapsed().as_secs_f64() * 1e6 / reps as f64;
        let (ours, theirs) = (ours.unwrap(), theirs.unwrap());
        let diff = ours.iter().flatten().zip(theirs.iter().flatten()).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        println!("{k:>5} {reps:>8} {ours_us:>14.2} {theirs_us:>14.2} {:>8.2} {diff:>12.2e}", ours_us / theirs_us);
    }
}

#[cfg(not(target_os = "macos"))]
fn main() { eprintln!("Accelerate is macOS's") }
