use std::sync::OnceLock;
static ZOBRIST_KEYS: OnceLock<[[u64; 2]; 400]> = OnceLock::new();
static SIDE_TO_MOVE: OnceLock<u64> = OnceLock::new();


fn prng_next(seed: &mut u64) -> u64 {
    let mut x = *seed;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *seed = x;
    x
}

pub fn init_zobrist() {
    let mut seed = 123456789;
    ZOBRIST_KEYS.get_or_init(|| {
        let mut keys = [[0u64; 2]; 400];

        for i in 0..400 {
            keys[i][0] = prng_next(&mut seed);
            keys[i][1] = prng_next(&mut seed);
        }
        keys
    });
    let stm = prng_next(&mut seed);
    SIDE_TO_MOVE.get_or_init(|| stm);

}

pub fn zobrist(idx: usize, player: usize) -> u64 {
    ZOBRIST_KEYS
        .get()
        .expect("Zobrist not initialized")
        [idx][player]
}

pub fn side_to_move() -> u64 {
    *SIDE_TO_MOVE.get().unwrap()
}
