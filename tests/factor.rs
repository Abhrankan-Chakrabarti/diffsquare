use diffsquare::factor::difference_of_squares;
use malachite::Integer;

#[test]
fn test_difference_of_squares() {
    let n = Integer::from(5959);
    let expected = (Integer::from(59), Integer::from(101));
    let expected_rev = (Integer::from(101), Integer::from(59));
    let mut iter = Integer::from(1);
    let precision = 6;
    let quiet = true;

    let result = difference_of_squares(&n, &mut iter, precision, quiet);

    assert!(
        result == Some(expected) || result == Some(expected_rev),
        "Unexpected factors for {}",
        n
    );
}

#[test]
fn test_difference_of_squares_prime() {
    let n = Integer::from(101);
    let mut iter = Integer::from(1);
    let precision = 6;
    let quiet = true;

    let result = difference_of_squares(&n, &mut iter, precision, quiet);

    assert!(
        result.is_none(),
        "Expected no factorization for prime {}",
        n
    );
}

#[test]
fn test_difference_of_squares_one() {
    let n = Integer::from(1);
    let mut iter = Integer::from(1);
    let precision = 6;
    let quiet = true;

    let result = difference_of_squares(&n, &mut iter, precision, quiet);

    assert!(result.is_none(), "Expected no factorization for {}", n);
}

#[test]
fn big_numbers() {
    // Each of these is a product of two 31-bit primes
    let numbers: Vec<u64> = vec![
        2761929023323646159,
        3189046231347719467,
        3234246546378360389,
        3869305776707280953,
        3167208188639390813,
        3088042782711408869,
        3628455596280801323,
        2953787574901819241,
        3909561575378030219,
        4357328471891213977,
        2824368080144930999,
        3348680054093203003,
        2704267100962222513,
        2916169237307181179,
        3669851121098875703,
    ];

    for &n_u64 in &numbers {
        let n = Integer::from(n_u64);
        let mut iter = Integer::from(1);
        let precision = 6;
        let quiet = true;

        let result = difference_of_squares(&n, &mut iter, precision, quiet);

        assert!(
            matches!(result, Some((ref p, ref q)) if p * q == n),
            "Failed to factor {} correctly",
            n
        );
    }
}

// ---- inputs that can never factor, and the ones that must ----

fn factor_quietly(n: &Integer) -> Option<(Integer, Integer)> {
    let mut iter = Integer::from(1);
    difference_of_squares(n, &mut iter, 6, true)
}

/// Sieve of Eratosthenes: `composite[n]` is true when 2 <= n < limit is not prime.
fn composite_table(limit: usize) -> Vec<bool> {
    let mut composite = vec![false; limit];
    let mut i = 2;
    while i * i < limit {
        if !composite[i] {
            let mut j = i * i;
            while j < limit {
                composite[j] = true;
                j += i;
            }
        }
        i += 1;
    }
    composite
}

#[test]
fn test_n_congruent_2_mod_4_is_rejected_immediately() {
    // a^2 - x^2 = n has no solution when n = 2 (mod 4): for even n both factors have the
    // same parity, so both are even and 4 divides n. Without an early exit this input would
    // search about n iterations (hours at this size).
    let n = Integer::from(2_u64) * Integer::from(1_000_003_u64) * Integer::from(1_000_033_u64);
    let started = std::time::Instant::now();

    let result = factor_quietly(&n);

    assert!(result.is_none());
    assert!(
        started.elapsed() < std::time::Duration::from_secs(1),
        "took {:?}",
        started.elapsed()
    );
}

#[test]
fn test_large_multiple_of_four_still_factors() {
    let (p, q) = (1_000_003_u64, 1_000_033_u64);
    let n = Integer::from(4_u64) * Integer::from(p) * Integer::from(q);

    let (a, b) = factor_quietly(&n).expect("4pq has a close factor pair");

    assert_eq!(&a * &b, n);
    assert!(a > 1 && b > 1);
}

#[test]
fn test_every_small_n_matches_trial_division() {
    // Fermat's method finds a non-trivial pair exactly for odd composites and for multiples
    // of 4. Primes, n = 2 (mod 4) and 1 have none.
    let composite = composite_table(3000);
    for n in 2_u64..3000 {
        let expected = n % 4 == 0 || (n % 2 == 1 && composite[n as usize]);
        let result = factor_quietly(&Integer::from(n));
        assert_eq!(result.is_some(), expected, "n = {n}");
        if let Some((p, q)) = result {
            assert_eq!(&p * &q, Integer::from(n), "n = {n}");
            assert!(p > 1 && q > 1, "n = {n}");
        }
    }
    assert!(factor_quietly(&Integer::from(1)).is_none());
}
