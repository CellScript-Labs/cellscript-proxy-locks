// SPDX-License-Identifier: MIT
// Index in each deployment half, in the same order as the signed proxy inputs.
pub const PROGRAMS: [(&str, &str); 7] = [
    ("lock-proxy-lock", "lock_proxy"),
    ("input-type-proxy-lock", "input_type_proxy"),
    ("output-type-proxy-lock", "output_type_proxy"),
    ("type-burn-lock", "type_burn"),
    ("single-use-lock", "single_use"),
    ("time-lock", "time_lock"),
    ("easy-to-discover-type", "discover"),
];
pub const MODES: [(&str, [usize; 7]); 3] =
    [("rust", [0, 1, 2, 3, 4, 5, 6]), ("cellscript", [7, 8, 9, 10, 11, 12, 13]), ("mixed", [7, 1, 9, 3, 11, 5, 13])];
