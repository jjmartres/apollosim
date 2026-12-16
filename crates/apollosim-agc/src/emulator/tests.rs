//! Every instruction, with its edge cases (±0, overflow) and its timing.
//!
//! Programs are hand-assembled octal placed at fixed address 4000, where a GOJAM starts.

use super::cpu::{FIXED_BANKS, FIXED_WORDS, reg};
use super::word::{MINUS_ONE16, MINUS_ZERO16};
use super::*;

// ----- a tiny assembler -----

const EXTEND: u16 = 6;
const INHINT: u16 = 4;
const RELINT: u16 = 3;
const RESUME: u16 = 0o50017;
const fn tc(k: u16) -> u16 {
    k
}
const fn ccs(k: u16) -> u16 {
    0o10000 + k
}
const fn tcf(k: u16) -> u16 {
    0o10000 + k
}
/// DAS K: the address field is K+1, the pair's low word.
const fn das(k: u16) -> u16 {
    0o20000 + k + 1
}
const fn lxch(k: u16) -> u16 {
    0o22000 + k
}
const fn incr(k: u16) -> u16 {
    0o24000 + k
}
const fn ads(k: u16) -> u16 {
    0o26000 + k
}
const fn ca(k: u16) -> u16 {
    0o30000 + k
}
const fn cs(k: u16) -> u16 {
    0o40000 + k
}
const fn index(k: u16) -> u16 {
    0o50000 + k
}
const fn dxch(k: u16) -> u16 {
    0o52000 + k + 1
}
const fn ts(k: u16) -> u16 {
    0o54000 + k
}
const fn xch(k: u16) -> u16 {
    0o56000 + k
}
const fn ad(k: u16) -> u16 {
    0o60000 + k
}
const fn mask(k: u16) -> u16 {
    0o70000 + k
}
// Extracodes (each after EXTEND).
const fn read(ch: u16) -> u16 {
    ch
}
const fn write(ch: u16) -> u16 {
    0o1000 + ch
}
const fn rand(ch: u16) -> u16 {
    0o2000 + ch
}
const fn wand(ch: u16) -> u16 {
    0o3000 + ch
}
const fn ror(ch: u16) -> u16 {
    0o4000 + ch
}
const fn wor(ch: u16) -> u16 {
    0o5000 + ch
}
const fn rxor(ch: u16) -> u16 {
    0o6000 + ch
}
const EDRUPT: u16 = 0o7000;
const fn dv(k: u16) -> u16 {
    0o10000 + k
}
const fn bzf(k: u16) -> u16 {
    0o10000 + k
}
const fn msu(k: u16) -> u16 {
    0o20000 + k
}
const fn qxch(k: u16) -> u16 {
    0o22000 + k
}
const fn aug(k: u16) -> u16 {
    0o24000 + k
}
const fn dim(k: u16) -> u16 {
    0o26000 + k
}
const fn dca(k: u16) -> u16 {
    0o30000 + k + 1
}
const fn dcs(k: u16) -> u16 {
    0o40000 + k + 1
}
const fn su(k: u16) -> u16 {
    0o60000 + k
}
const fn bzmf(k: u16) -> u16 {
    0o60000 + k
}
const fn mp(k: u16) -> u16 {
    0o70000 + k
}

/// Erasable scratch words (unswitched bank E0).
const X: u16 = 0o100;
const Y: u16 = 0o101;

/// A computer running `program` from 4000; `data` follows it from 4100.
fn agc(program: &[u16], data: &[u16]) -> Cpu {
    let mut fixed = Box::new([[0; FIXED_WORDS]; FIXED_BANKS]);
    fixed[2][..program.len()].copy_from_slice(program);
    fixed[2][0o100..0o100 + data.len()].copy_from_slice(data);
    Cpu::new(fixed)
}

/// Runs `steps` instructions and returns the cycles they took.
fn run(cpu: &mut Cpu, steps: usize) -> u32 {
    (0..steps).map(|_| cpu.step()).sum()
}

// ----- registers and memory -----

#[test]
fn a_gojam_starts_at_4000() {
    let cpu = agc(&[ca(0o4100)], &[0o12345]);
    assert_eq!(cpu.z(), 0o4001);
    assert_eq!(cpu.b(), ca(0o4100));
    assert!(format!("{cpu:?}").contains("Cpu"));
}

#[test]
fn ca_cs_and_the_sign_extension() {
    let mut cpu = agc(&[ca(0o4100)], &[0o40000]);
    run(&mut cpu, 1);
    assert_eq!(cpu.a(), 0o140000, "a negative word is sign-extended");
    let mut cpu = agc(&[cs(0o4100)], &[0o00005]);
    assert_eq!(run(&mut cpu, 1), 2);
    assert_eq!(cpu.a(), 0o177772);
    // CS A complements all 16 bits (COM).
    let mut cpu = agc(&[ca(0o4100), cs(reg::A)], &[0o00001]);
    run(&mut cpu, 2);
    assert_eq!(cpu.a(), MINUS_ONE16);
}

#[test]
fn the_zero_register_and_fixed_memory_ignore_writes() {
    let mut cpu = agc(
        &[ca(0o4100), ts(reg::ZERO), xch(0o4100), ca(reg::ZERO)],
        &[0o777],
    );
    run(&mut cpu, 4);
    assert_eq!(cpu.a(), 0);
    assert_eq!(cpu.peek(0o4100), 0o777);
}

#[test]
fn bank_registers() {
    // EB = 3 → E3 at 1400; FB = 5 → bank 5 at 2000; BB mirrors both.
    let mut fixed = Box::new([[0; FIXED_WORDS]; FIXED_BANKS]);
    fixed[2][..5].copy_from_slice(&[ca(0o4100), ts(reg::EB), ca(0o4101), ts(reg::FB), ca(0o2000)]);
    fixed[2][0o100..0o102].copy_from_slice(&[0o1400, 0o12000]);
    fixed[5][0] = 0o777;
    let mut cpu = Cpu::new(fixed);
    cpu.set_erasable(3, 0o12, 0o4321);
    run(&mut cpu, 5);
    assert_eq!(cpu.erasable_bank(), 3);
    assert_eq!(cpu.fixed_bank(), 5);
    assert_eq!(cpu.bb(), 0o12003);
    assert_eq!(cpu.a(), 0o777);
    assert_eq!(cpu.peek(0o1412), 0o4321);
    assert_eq!(cpu.erasable(3, 0o12), 0o4321);
    assert_eq!(cpu.peek(reg::BB), 0o12003);
    // BB sets both.
    let mut cpu = agc(
        &[ca(0o4100), ts(reg::BB), ca(reg::EB), ts(X), ca(reg::FB)],
        &[0o24007],
    );
    run(&mut cpu, 5);
    assert_eq!(cpu.peek(X), 0o3400);
    assert_eq!(cpu.a(), 0o24000);
}

#[test]
fn unswitched_erasable_overlaps_e0_to_e2() {
    let mut cpu = agc(&[ca(0o4100), ts(reg::EB), ca(0o1405)], &[0o1000]);
    cpu.set_erasable(2, 5, 0o55);
    run(&mut cpu, 3);
    assert_eq!(cpu.a(), 0o55);
    assert_eq!(cpu.peek(0o1005), 0o55);
}

#[test]
fn the_superbank_bit_selects_banks_40_to_43() {
    let program = [
        ca(0o4100),
        ts(reg::FB),
        ca(0o4101),
        EXTEND,
        write(7),
        ca(0o2000),
    ];
    let bank = |superbank: u16| {
        let mut fixed = Box::new([[0; FIXED_WORDS]; FIXED_BANKS]);
        fixed[2][..6].copy_from_slice(&program);
        fixed[2][0o100..0o102].copy_from_slice(&[0o60000, superbank]);
        fixed[0o30][0] = 0o30;
        fixed[0o40][0] = 0o40;
        let mut cpu = Cpu::new(fixed);
        run(&mut cpu, 6);
        cpu
    };
    assert_eq!(bank(0).a(), 0o30, "superbank bit clear: bank 30");
    let mut cpu = bank(0o100);
    assert_eq!(cpu.channel(7), 0o100);
    assert_eq!(cpu.fixed_bank(), 0o40);
    assert_eq!(cpu.a(), 0o40);
    // Banks 44–47 do not exist: they read 0.
    cpu.poke(reg::FB, 0o76000);
    assert_eq!(cpu.peek(0o2000), 0);
}

#[test]
fn editing_registers_edit_on_write_and_on_read() {
    // CYR: 00003 → 40001; reading it cycles it again.
    let mut cpu = agc(&[ca(0o4100), ts(reg::CYR), ca(reg::CYR)], &[0o00003]);
    run(&mut cpu, 3);
    assert_eq!(cpu.a(), 0o140001);
    assert_eq!(cpu.peek(reg::CYR), 0o160000);
    // SR keeps the sign; CYL cycles left; EDOP keeps bits 14–8 shifted down.
    let mut cpu = agc(
        &[
            ca(0o4100),
            ts(reg::SR),
            ca(0o4100),
            ts(reg::CYL),
            ca(0o4101),
            ts(reg::EDOP),
        ],
        &[0o40002, 0o37600],
    );
    run(&mut cpu, 6);
    assert_eq!(cpu.peek(reg::SR), extend16(0o60001));
    assert_eq!(cpu.peek(reg::CYL), 0o5);
    assert_eq!(cpu.peek(reg::EDOP), 0o177);
    cpu.poke(reg::CYR, 0o1);
    assert_eq!(cpu.peek(reg::CYR), 0o1);
}

fn extend16(word: u16) -> u16 {
    word::extend(word)
}

// ----- transfers of control -----

#[test]
fn tc_sets_q_and_tc_q_returns() {
    // 4000 TC 4003; 4001 CA 4100; 4002 TCF 4002; 4003 RETURN.
    let mut cpu = agc(&[tc(0o4003), ca(0o4100), tcf(0o4002), tc(reg::Q)], &[0o7]);
    assert_eq!(run(&mut cpu, 1), 1);
    assert_eq!(cpu.q(), 0o4001);
    assert_eq!(cpu.z(), 0o4004);
    // RETURN executes Q (4001) from address 2: a TC 4001, leaving Q at 3.
    run(&mut cpu, 3);
    assert_eq!(cpu.a(), 0o7);
    assert_eq!(cpu.q(), 3);
    assert_eq!(cpu.z(), 0o4003);
    assert_eq!(run(&mut cpu, 1), 1, "TCF");
    assert_eq!(cpu.z(), 0o4003);
}

#[test]
fn tc_a_executes_the_accumulator() {
    // A holds TC 4004: TC A executes it from address 0, so Q is left at 1.
    let mut cpu = agc(
        &[ca(0o4100), tc(reg::A), 0, 0, ca(0o4101)],
        &[tc(0o4004), 0o55],
    );
    run(&mut cpu, 4);
    assert_eq!(cpu.a(), 0o55);
    assert_eq!(cpu.q(), 1);
}

#[test]
fn ccs_branches_four_ways_and_diminishes() {
    // CCS X; +: TCF P; +0: TCF Z; −: TCF M; −0: TCF MZ.
    let program = [ccs(X), tcf(0o4010), tcf(0o4011), tcf(0o4012), tcf(0o4013)];
    for (x, target, a) in [
        (0o00005, 0o4010, 0o4),
        (0o00001, 0o4010, 0),
        (0, 0o4011, 0),
        (0o77772, 0o4012, 0o4),
        (0o77776, 0o4012, 0),
        (0o77777, 0o4013, 0),
    ] {
        let mut cpu = agc(&program, &[]);
        cpu.set_erasable(0, usize::from(X), x);
        assert_eq!(run(&mut cpu, 1), 2);
        run(&mut cpu, 1);
        assert_eq!(cpu.z(), target + 1, "CCS {x:05o}");
        assert_eq!(cpu.a(), a, "CCS {x:05o}");
    }
}

#[test]
fn ccs_a_counts_through_overflow() {
    // A = +1 with positive overflow (040001): CCS A → 040000, then 037777.
    let mut cpu = agc(
        &[ccs(reg::A), tcf(0o4003), 0, ccs(reg::A), tcf(0o4006), 0, 0],
        &[],
    );
    cpu.poke(reg::A, 0o040001);
    run(&mut cpu, 2);
    assert_eq!(cpu.a(), 0o040000);
    run(&mut cpu, 1);
    assert_eq!(cpu.a(), 0o037777);
    // Negative overflow takes the negative branch and becomes positive overflow.
    let mut cpu = agc(
        &[
            ccs(reg::A),
            tcf(0o4010),
            tcf(0o4010),
            tcf(0o4011),
            tcf(0o4011),
        ],
        &[],
    );
    cpu.poke(reg::A, 0o137776);
    run(&mut cpu, 2);
    assert_eq!(cpu.z(), 0o4012);
    assert_eq!(cpu.a(), 0o040000);
}

#[test]
fn bzf_and_bzmf_branch_on_zero_and_minus() {
    let check = |a: u16, op: u16, taken: bool| {
        let mut cpu = agc(&[EXTEND, op, 0, 0], &[]);
        cpu.poke(reg::A, a);
        run(&mut cpu, 1);
        let cycles = run(&mut cpu, 1);
        assert_eq!(cpu.z() == 0o4004, taken, "{op:05o} with A = {a:06o}");
        assert_eq!(cycles, if taken { 1 } else { 2 });
    };
    for (a, zero, minus) in [
        (0, true, true),
        (MINUS_ZERO16, true, true),
        (5, false, false),
        (MINUS_ONE16, false, true),
        (0o040000, false, false),
        (0o100000, false, true),
    ] {
        check(a, bzf(0o4003), zero);
        check(a, bzmf(0o4003), minus);
    }
}

// ----- arithmetic -----

#[test]
fn ad_su_and_overflow() {
    let mut cpu = agc(&[ca(0o4100), ad(0o4101)], &[0o37777, 0o00001]);
    run(&mut cpu, 2);
    assert_eq!(cpu.a(), 0o040000, "positive overflow is kept in A");
    // (+1) + (−1) = −0.
    let mut cpu = agc(&[ca(0o4100), ad(0o4101)], &[1, 0o77776]);
    run(&mut cpu, 2);
    assert_eq!(cpu.a(), MINUS_ZERO16);
    // SU: 1 − 1 = −0, and AD A doubles.
    let mut cpu = agc(&[ca(0o4100), EXTEND, su(X), ad(reg::A)], &[1]);
    cpu.set_erasable(0, usize::from(X), 1);
    run(&mut cpu, 3);
    assert_eq!(cpu.a(), MINUS_ZERO16);
    run(&mut cpu, 1);
    assert_eq!(cpu.a(), MINUS_ZERO16);
}

#[test]
fn ads_incr_aug_dim() {
    let mut cpu = agc(
        &[ca(0o4100), ads(X), incr(Y), EXTEND, aug(X), EXTEND, dim(Y)],
        &[0o3],
    );
    cpu.set_erasable(0, usize::from(X), 0o4);
    cpu.set_erasable(0, usize::from(Y), 0o77775);
    run(&mut cpu, 2);
    assert_eq!(cpu.peek(X), 0o7);
    assert_eq!(cpu.a(), 0o7);
    run(&mut cpu, 1);
    assert_eq!(cpu.peek(Y), extend16(0o77776));
    run(&mut cpu, 2);
    assert_eq!(cpu.peek(X), 0o10, "AUG of a positive adds one");
    run(&mut cpu, 2);
    assert_eq!(cpu.peek(Y), extend16(0o77777), "DIM of −1 gives −0");
    // AUG of a negative subtracts one; DIM leaves ±0; +1 diminishes to −0.
    let mut cpu = agc(&[EXTEND, aug(X), EXTEND, dim(Y), EXTEND, dim(reg::A)], &[]);
    cpu.set_erasable(0, usize::from(X), 0o77775);
    cpu.set_erasable(0, usize::from(Y), 0o77777);
    cpu.poke(reg::A, 1);
    run(&mut cpu, 6);
    assert_eq!(cpu.peek(X), extend16(0o77774));
    assert_eq!(cpu.peek(Y), extend16(0o77777));
    assert_eq!(cpu.a(), MINUS_ZERO16);
    // INCR of +16383 in memory wraps to +0.
    let mut cpu = agc(&[incr(X), incr(reg::A)], &[]);
    cpu.set_erasable(0, usize::from(X), 0o37777);
    cpu.poke(reg::A, 0o37777);
    run(&mut cpu, 2);
    assert_eq!(cpu.peek(X), 0);
    assert_eq!(cpu.a(), 0o040000, "in A, INCR overflows");
}

#[test]
fn timers_overflow_into_time2_and_interrupts() {
    let mut cpu = agc(
        &[
            incr(reg::TIME1),
            incr(reg::TIME3),
            incr(reg::TIME4),
            EXTEND,
            aug(reg::TIME5),
        ],
        &[],
    );
    for timer in [reg::TIME1, reg::TIME3, reg::TIME4, reg::TIME5] {
        cpu.poke(timer, 0o37777);
    }
    cpu.poke(reg::TIME2, 5);
    cpu.poke(reg::A, 0);
    // Inhibit so that the interrupts stay pending.
    cpu.poke(reg::Q, 0);
    let mut inhibited = agc(&[INHINT], &[]);
    run(&mut inhibited, 1);
    assert!(inhibited.inhibited());
    run(&mut cpu, 1);
    assert_eq!(cpu.peek(reg::TIME1), 0);
    assert_eq!(cpu.peek(reg::TIME2), 6);
    run(&mut cpu, 1);
    assert!(cpu.requested(Interrupt::T3));
}

#[test]
fn das_ddoubl_and_the_carry() {
    // (A,L) = (1, 37777) added to (X,Y) = (2, 1): low overflows into high.
    let mut cpu = agc(
        &[ca(0o4100), ts(reg::L), ca(0o4102), das(X)],
        &[0o37777, 0, 1],
    );
    cpu.set_erasable(0, usize::from(X), 2);
    cpu.set_erasable(0, usize::from(Y), 1);
    run(&mut cpu, 3);
    assert_eq!(cpu.l(), 0o37777);
    assert_eq!(run(&mut cpu, 1), 3);
    assert_eq!(cpu.peek(Y), 0);
    assert_eq!(cpu.peek(X), 4);
    assert_eq!((cpu.a(), cpu.l()), (0, 0), "no overflow: A = +0, L = +0");
    // An overflow of the high word leaves +1 in A.
    let mut cpu = agc(&[ca(0o4100), das(X)], &[0o20000]);
    cpu.set_erasable(0, usize::from(X), 0o20000);
    run(&mut cpu, 2);
    assert_eq!(cpu.a(), 1);
    assert_eq!(cpu.peek(X), 0);
    // DDOUBL (DAS A) doubles A,L in place.
    let mut cpu = agc(
        &[ca(0o4100), ts(reg::L), ca(0o4101), das(reg::A)],
        &[0o30000, 3],
    );
    run(&mut cpu, 4);
    assert_eq!(cpu.a(), 0o000007, "3 + 3 + the carry of the low word");
    assert_eq!(cpu.l(), 0o20000);
}

#[test]
fn mp_signs_and_zeros() {
    let product = |a: u16, k: u16| {
        let mut cpu = agc(&[EXTEND, mp(X)], &[]);
        cpu.poke(reg::A, extend16(a));
        cpu.set_erasable(0, usize::from(X), k);
        assert_eq!(run(&mut cpu, 2), 4);
        (word::correct(cpu.a()), cpu.l())
    };
    // 0.5 × 0.5 = 0.25.
    assert_eq!(product(0o20000, 0o20000), (0o10000, 0));
    // 2 × 2 (integers) = 4 in L.
    assert_eq!(product(2, 2), (0, 4));
    assert_eq!(
        product(2, 0o77775),
        (0o77777, 0o77773),
        "negative product, L agrees"
    );
    assert_eq!(
        product(0, 0o77775),
        (0o77777, 0o77777),
        "+0 × negative is −0"
    );
    assert_eq!(
        product(0o77777, 5),
        (0o77777, 0o77777),
        "−0 × positive is −0"
    );
    assert_eq!(product(0o77777, 0o77772), (0, 0), "−0 × negative is +0");
    assert_eq!(product(5, 0o77777), (0, 0), "nonzero × −0 is +0");
    // SQUARE (MP A).
    let mut cpu = agc(&[EXTEND, mp(reg::A)], &[]);
    cpu.poke(reg::A, extend16(0o77775));
    run(&mut cpu, 2);
    assert_eq!(cpu.l(), 4);
}

#[test]
fn dv_matches_the_manual_examples() {
    // (A, L, K) → (A, L), from SRC-04's table of DV examples.
    let cases = [
        (0o17777, 0o40000, 0o20000, 0o37774, 0o00001),
        (0o17777, 0o40000, 0o57777, 0o40003, 0o00001),
        (0o60000, 0o37777, 0o20000, 0o40003, 0o77776),
        (0o60000, 0o37777, 0o57777, 0o37774, 0o77776),
        (0o17777, 0o37777, 0o20000, 0o37777, 0o17777),
        (0o37776, 0o00000, 0o37776, 0o37777, 0o37776),
        (0o00000, 0o77777, 0o00000, 0o40000, 0o77777),
        (0o00000, 0o77777, 0o77777, 0o37777, 0o77777),
        (0o77777, 0o00000, 0o00000, 0o37777, 0o00000),
        (0o77777, 0o00000, 0o77777, 0o40000, 0o00000),
    ];
    for (a, l, k, quotient, remainder) in cases {
        let mut cpu = agc(&[EXTEND, dv(X)], &[]);
        cpu.poke(reg::A, extend16(a));
        cpu.poke(reg::L, extend16(l));
        cpu.set_erasable(0, usize::from(X), k);
        assert_eq!(run(&mut cpu, 2), 7);
        assert_eq!(
            (word::correct(cpu.a()), cpu.l()),
            (quotient, remainder),
            "DV ({a:05o},{l:05o}) / {k:05o}"
        );
    }
    // A zero dividend and a nonzero divisor: A = ±0, L unchanged.
    let mut cpu = agc(&[EXTEND, dv(X)], &[]);
    cpu.poke(reg::L, 0);
    cpu.set_erasable(0, usize::from(X), 0o77770);
    run(&mut cpu, 2);
    assert_eq!((cpu.a(), cpu.l()), (MINUS_ZERO16, 0));
}

#[test]
fn msu_takes_unsigned_differences() {
    let difference = |a: u16, k: u16| {
        let mut cpu = agc(&[EXTEND, msu(X)], &[]);
        cpu.poke(reg::A, a);
        cpu.set_erasable(0, usize::from(X), k);
        run(&mut cpu, 2);
        cpu.a()
    };
    assert_eq!(difference(5, 3), 2);
    // 0 − 1 (two's complement 77777) is −1 in ones' complement.
    assert_eq!(difference(0, 1), MINUS_ONE16);
    // Across the wrap of a CDU angle: 1 − 77777 = 2.
    assert_eq!(difference(1, 0o77777), 2);
}

#[test]
fn mask_and_the_channel_logic() {
    let mut cpu = agc(&[ca(0o4100), mask(0o4101)], &[0o70707, 0o12345]);
    run(&mut cpu, 2);
    assert_eq!(cpu.a(), extend16(0o70707 & 0o12345));
    // MASK Q uses all 16 bits.
    let mut cpu = agc(&[mask(reg::Q)], &[]);
    cpu.poke(reg::A, 0o140000);
    cpu.poke(reg::Q, 0o100000);
    run(&mut cpu, 1);
    assert_eq!(cpu.a(), 0o100000);
    // READ, WRITE, RAND, WAND, ROR, WOR, RXOR on channel 10 and on Q (channel 2).
    let program = [
        EXTEND,
        write(0o10),
        EXTEND,
        read(0o13),
        EXTEND,
        ror(0o10),
        EXTEND,
        rand(0o14),
        EXTEND,
        wor(0o15),
        EXTEND,
        wand(0o16),
        EXTEND,
        rxor(0o16),
    ];
    let mut cpu = agc(&program, &[]);
    cpu.poke(reg::A, 0o00017);
    cpu.set_channel(0o13, 0o00360);
    cpu.set_channel(0o14, 0o00077);
    cpu.set_channel(0o15, 0o10000);
    cpu.set_channel(0o16, 0o10077);
    run(&mut cpu, 2);
    assert_eq!(cpu.channel(0o10), 0o17);
    run(&mut cpu, 2);
    assert_eq!(cpu.a(), 0o360);
    run(&mut cpu, 2);
    assert_eq!(cpu.a(), 0o377);
    run(&mut cpu, 2);
    assert_eq!(cpu.a(), 0o77);
    run(&mut cpu, 2);
    assert_eq!((cpu.a(), cpu.channel(0o15)), (0o10077, 0o10077));
    run(&mut cpu, 2);
    assert_eq!((cpu.a(), cpu.channel(0o16)), (0o10077, 0o10077));
    run(&mut cpu, 2);
    assert_eq!(cpu.a(), 0);
    // Channels 1 and 2 are L and Q; channel 7 keeps only its superbank bits.
    let mut cpu = agc(&[EXTEND, read(2), EXTEND, write(1), EXTEND, wor(7)], &[]);
    cpu.poke(reg::Q, 0o140005);
    run(&mut cpu, 2);
    assert_eq!(cpu.a(), 0o140005, "READ 2 takes Q's 16 bits");
    run(&mut cpu, 2);
    assert_eq!(cpu.l(), 0o40005);
    run(&mut cpu, 2);
    assert_eq!(cpu.channel(7), 0o000);
    assert_eq!(cpu.channel(1), 0o40005);
}

// ----- exchanges and stores -----

#[test]
fn ts_stores_and_skips_on_overflow() {
    let mut cpu = agc(&[ts(X), tcf(0o4010), tcf(0o4011)], &[]);
    cpu.poke(reg::A, 0o040003);
    assert_eq!(run(&mut cpu, 1), 2);
    assert_eq!(cpu.peek(X), 3, "stored overflow-corrected");
    assert_eq!(cpu.a(), 1);
    run(&mut cpu, 1);
    assert_eq!(cpu.z(), 0o4012, "skipped");
    // No overflow: A kept, no skip; TS Q keeps 16 bits.
    let mut cpu = agc(&[ts(reg::Q), tcf(0o4010)], &[]);
    cpu.poke(reg::A, 0o140003);
    run(&mut cpu, 2);
    assert_eq!(cpu.q(), 0o140003);
    assert_eq!(cpu.z(), 0o4011);
    // Negative overflow leaves −1. OVSK (TS A) skips without touching A.
    let mut cpu = agc(&[ts(X), 0, ts(reg::A), tcf(0o4010), tcf(0o4011)], &[]);
    cpu.poke(reg::A, 0o100000);
    run(&mut cpu, 1);
    assert_eq!(cpu.a(), MINUS_ONE16);
    assert_eq!(cpu.peek(X), extend16(0o40000));
    cpu.poke(reg::A, 0o040000);
    run(&mut cpu, 2);
    assert_eq!(cpu.a(), 0o040000);
    assert_eq!(cpu.z(), 0o4012);
}

#[test]
fn xch_lxch_qxch_dxch() {
    let mut cpu = agc(&[xch(X), lxch(X), EXTEND, qxch(X)], &[]);
    cpu.poke(reg::A, 0o11);
    cpu.poke(reg::L, 0o22);
    cpu.poke(reg::Q, 0o140033);
    cpu.set_erasable(0, usize::from(X), 0o44);
    run(&mut cpu, 1);
    assert_eq!((cpu.a(), cpu.peek(X)), (0o44, 0o11));
    run(&mut cpu, 1);
    assert_eq!((cpu.l(), cpu.peek(X)), (0o11, 0o22));
    run(&mut cpu, 2);
    assert_eq!((cpu.q(), cpu.peek(X)), (0o22, extend16(0o40033)));
    // XCH Q swaps 16 bits; ZL (LXCH 7) clears L.
    let mut cpu = agc(&[xch(reg::Q), lxch(reg::ZERO)], &[]);
    cpu.poke(reg::A, 0o040001);
    cpu.poke(reg::Q, 0o100002);
    cpu.poke(reg::L, 5);
    run(&mut cpu, 2);
    assert_eq!((cpu.a(), cpu.q(), cpu.l()), (0o100002, 0o040001, 0));
    // DXCH X: A ↔ X, L ↔ Y.
    let mut cpu = agc(&[dxch(X)], &[]);
    cpu.poke(reg::A, 1);
    cpu.poke(reg::L, 2);
    cpu.set_erasable(0, usize::from(X), 3);
    cpu.set_erasable(0, usize::from(Y), 4);
    assert_eq!(run(&mut cpu, 1), 3);
    assert_eq!((cpu.a(), cpu.l(), cpu.peek(X), cpu.peek(Y)), (3, 4, 1, 2));
}

#[test]
fn dtcf_and_dtcb_jump_across_banks() {
    let mut fixed = Box::new([[0; FIXED_WORDS]; FIXED_BANKS]);
    // DTCF: A = FB of bank 7, L = 2005 → jumps to bank 7, word 5.
    fixed[2][..4].copy_from_slice(&[ca(0o4100), ts(reg::L), ca(0o4102), dxch(reg::FB)]);
    fixed[2][0o100..0o103].copy_from_slice(&[0o2005, 0o2005, 0o16000]);
    fixed[7][5] = ca(0o4103);
    fixed[2][0o103] = 0o66;
    let mut cpu = Cpu::new(fixed.clone());
    assert_eq!(run(&mut cpu, 4), 9);
    assert_eq!(cpu.fixed_bank(), 7);
    assert_eq!(cpu.l(), 0o4004, "the return address");
    run(&mut cpu, 1);
    assert_eq!(cpu.a(), 0o66);
    // DTCB: A = 2005 (Z), L = BB with bank 7 and E5.
    fixed[2][..4].copy_from_slice(&[ca(0o4104), ts(reg::L), ca(0o4100), dxch(reg::Z)]);
    fixed[2][0o104] = 0o16005;
    let mut cpu = Cpu::new(fixed);
    run(&mut cpu, 4);
    assert_eq!((cpu.fixed_bank(), cpu.erasable_bank()), (7, 5));
    run(&mut cpu, 1);
    assert_eq!(cpu.a(), 0o66);
}

#[test]
fn dca_and_dcs_load_the_low_word_first() {
    let mut cpu = agc(&[EXTEND, dca(0o4100), EXTEND, dcs(0o4100)], &[0o11, 0o22]);
    assert_eq!(run(&mut cpu, 2), 4);
    assert_eq!((cpu.a(), cpu.l()), (0o11, 0o22));
    run(&mut cpu, 2);
    assert_eq!((cpu.a(), cpu.l()), (extend16(0o77766), 0o77755));
    // DCA L: both A and L get Q.
    let mut cpu = agc(&[EXTEND, dca(reg::L)], &[]);
    cpu.poke(reg::Q, 0o123);
    run(&mut cpu, 2);
    assert_eq!((cpu.a(), cpu.l()), (0o123, 0o123));
}

// ----- INDEX, EXTEND and interrupts -----

#[test]
fn index_adds_to_the_next_instruction() {
    // INDEX X (X = 2); CA 4100 → CA 4102.
    let mut cpu = agc(&[index(X), ca(0o4100)], &[0o1, 0o2, 0o3]);
    cpu.set_erasable(0, usize::from(X), 2);
    assert_eq!(run(&mut cpu, 1), 2);
    run(&mut cpu, 1);
    assert_eq!(cpu.a(), 0o3);
    // A negative index: −1 + TC 4100 = TC 4077.
    let mut cpu = agc(&[index(X), tc(0o4100)], &[]);
    cpu.set_erasable(0, usize::from(X), 0o77776);
    run(&mut cpu, 2);
    assert_eq!(cpu.z(), 0o4100);
}

#[test]
fn an_indexed_tc_6_is_extend() {
    // X = 6: INDEX X; TC 0 → TC 6, which is EXTEND whatever formed it (as in Virtual AGC).
    let mut cpu = agc(&[index(X), tc(0)], &[]);
    cpu.set_erasable(0, usize::from(X), 6);
    run(&mut cpu, 2);
    assert!(cpu.extracode());
    assert_eq!(cpu.z(), 0o4003);
}

#[test]
fn extracode_persists_through_index() {
    // EXTEND; INDEX X (12-bit extracode INDEX); MP 4100 → MP 4101.
    let mut cpu = agc(&[EXTEND, 0o50000 + X, mp(0o4100)], &[0o2, 0o3]);
    cpu.poke(reg::A, 2);
    cpu.set_erasable(0, usize::from(X), 1);
    assert_eq!(run(&mut cpu, 1), 1);
    assert!(cpu.extracode());
    run(&mut cpu, 1);
    assert!(cpu.extracode(), "INDEX keeps the extracode flag");
    run(&mut cpu, 1);
    assert_eq!(cpu.l(), 6);
    assert!(!cpu.extracode());
}

#[test]
fn interrupts_save_z_and_b_and_resume() {
    let mut fixed = Box::new([[0; FIXED_WORDS]; FIXED_BANKS]);
    // Main program: INCR X forever.
    fixed[2][..2].copy_from_slice(&[incr(X), tcf(0o4000)]);
    // T3RUPT at 4014: INCR Y; RESUME.
    fixed[2][0o14..0o16].copy_from_slice(&[incr(Y), RESUME]);
    let mut cpu = Cpu::new(fixed);
    run(&mut cpu, 1);
    cpu.request(Interrupt::T3);
    assert_eq!(run(&mut cpu, 1), 3, "entering an interrupt takes 3 MCT");
    assert!(cpu.in_interrupt());
    assert!(!cpu.requested(Interrupt::T3));
    assert_eq!(cpu.peek(reg::ZRUPT), 0o4002);
    assert_eq!(cpu.peek(reg::BRUPT), tcf(0o4000));
    run(&mut cpu, 2);
    assert_eq!(cpu.peek(Y), 1);
    assert!(!cpu.in_interrupt());
    run(&mut cpu, 2);
    assert_eq!(cpu.peek(X), 2, "back in the main program");
}

#[test]
fn interrupts_wait_for_inhint_overflow_extracode_and_priority() {
    let mut fixed = Box::new([[0; FIXED_WORDS]; FIXED_BANKS]);
    fixed[2][..6].copy_from_slice(&[INHINT, RELINT, ca(X), EXTEND, read(0o30), ts(X)]);
    fixed[2][0o10] = tcf(0o4010);
    fixed[2][0o14] = tcf(0o4014);
    let mut cpu = Cpu::new(fixed);
    run(&mut cpu, 1);
    cpu.request(Interrupt::T3);
    cpu.request(Interrupt::T5);
    assert_eq!(cpu.z(), 0o4002);
    run(&mut cpu, 1);
    assert!(cpu.requested(Interrupt::T5), "INHINT held them");
    // After RELINT: T5 first (higher priority).
    run(&mut cpu, 1);
    assert!(!cpu.requested(Interrupt::T5));
    assert_eq!(cpu.z(), 0o4011);
    assert!(cpu.requested(Interrupt::T3), "T3 waits for RESUME");
    // Overflow in A and a pending extracode hold interrupts.
    let mut fixed = Box::new([[0; FIXED_WORDS]; FIXED_BANKS]);
    fixed[2][..3].copy_from_slice(&[ad(reg::A), EXTEND, read(0o30)]);
    let mut cpu = Cpu::new(fixed);
    cpu.poke(reg::A, 0o30000);
    run(&mut cpu, 1);
    cpu.request(Interrupt::Key1);
    assert_eq!(run(&mut cpu, 1), 1, "overflow: EXTEND runs, no interrupt");
    assert_eq!(run(&mut cpu, 1), 2, "extracode pending: READ runs");
    // No interrupt just before INHINT, RELINT or EXTEND.
    let mut cpu = agc(&[ca(X), INHINT, RELINT, EXTEND, read(0o30), ca(X)], &[]);
    run(&mut cpu, 1);
    cpu.request(Interrupt::Key1);
    assert_eq!(
        run(&mut cpu, 4),
        1 + 1 + 1 + 2,
        "INHINT, RELINT, EXTEND, READ"
    );
    assert_eq!(run(&mut cpu, 1), 3, "then the interrupt");
}

#[test]
fn edrupt_acts_as_an_interrupt_to_address_0() {
    let mut cpu = agc(&[EXTEND, EDRUPT], &[]);
    cpu.poke(reg::A, tcf(0o4000));
    run(&mut cpu, 1);
    assert_eq!(run(&mut cpu, 1), 3);
    assert!(cpu.in_interrupt());
    assert_eq!(cpu.peek(reg::ZRUPT), 0o4002);
    assert_eq!(cpu.z(), 1);
    assert_eq!(cpu.b(), tcf(0o4000));
}

#[test]
fn restart_and_vectors() {
    let vectors: Vec<u16> = Interrupt::ALL.iter().map(|i| i.vector()).collect();
    assert_eq!(
        vectors,
        [
            0o4004, 0o4010, 0o4014, 0o4020, 0o4024, 0o4030, 0o4034, 0o4040, 0o4044, 0o4050
        ]
    );
    let mut cpu = agc(&[INHINT, EXTEND], &[]);
    run(&mut cpu, 2);
    cpu.request(Interrupt::Hand);
    cpu.restart();
    assert!(!cpu.inhibited() && !cpu.extracode() && !cpu.requested(Interrupt::Hand));
    assert_eq!(cpu.z(), 0o4001);
}

#[test]
fn cycles_add_up() {
    let mut cpu = agc(&[ca(0o4100), EXTEND, dv(X), tcf(0o4000)], &[1]);
    cpu.set_erasable(0, usize::from(X), 2);
    run(&mut cpu, 4);
    assert_eq!(cpu.cycles(), 2 + 1 + 6 + 1);
    assert_eq!(MCT_NANOS, 11_719);
}

// ----- the flight software -----

#[test]
fn luminary099_starts_and_settles() {
    let rope = apollosim_rope::Rope::luminary099();
    let mut cpu = Cpu::new(Box::new(*rope.banks()));
    // The restart entry: INHINT; CAF GOBB; XCH BBANK; TCF GOPROG [SRC-30 p. 1590].
    let mut entry = Vec::new();
    for _ in 0..4 {
        entry.push(word::correct(cpu.b()));
        cpu.step();
    }
    assert_eq!(entry, [INHINT, ca(0o4054), xch(reg::BB), tcf(0o2667)]);
    // Ten seconds of flight software with its timers running: the waitlist (T3RUPT), the
    // DSKY and IMU cycle (T4RUPT every 120 ms), the DAP idler (T5RUPT every 100 ms), and no
    // alarm restarting the computer.
    let mut entries = [0_u32; 10];
    while cpu.cycles() < 853_334 {
        let before = cpu.in_interrupt();
        cpu.step();
        if !before && cpu.in_interrupt() {
            let vector = cpu.z() - 1;
            if let Some(i) = Interrupt::ALL.iter().position(|i| i.vector() == vector) {
                entries[i] += 1;
            }
        }
    }
    assert_eq!(cpu.restarts(), 0);
    assert_eq!(cpu.channel(0o77), 0);
    let [_, t5, t3, t4, ..] = entries;
    assert_eq!(t5, 100, "T5RUPT");
    assert!(t3 > 0, "T3RUPT");
    assert!((83..=100).contains(&t4), "T4RUPT {t4}");
    assert_eq!(cpu.peek(reg::TIME1), 1000, "10 ms counts");
}

// ----- conformance with the Virtual AGC emulator -----

#[test]
fn bank_registers_read_sign_extended() {
    // FB = bank 20 has bit 15 set: LXCH FB keeps it in L, CA FB extends it into A.
    let mut cpu = agc(&[lxch(reg::FB), lxch(reg::FB), ca(reg::FB)], &[]);
    // poke takes 16-bit words: bank 20 is 140000 sign-extended.
    cpu.poke(reg::FB, 0o140000);
    cpu.poke(reg::L, 0o36000);
    run(&mut cpu, 1);
    assert_eq!(cpu.l(), 0o40000);
    assert_eq!(cpu.fixed_bank(), 0o17);
    run(&mut cpu, 2);
    assert_eq!(cpu.a(), 0o140000);
}

#[test]
fn a_zero_quotient_is_plus_zero() {
    // +0,+1 / −5: the quotient is +0 whatever the signs; the remainder keeps the dividend's.
    let mut cpu = agc(&[EXTEND, dv(X)], &[]);
    cpu.poke(reg::L, 1);
    cpu.set_erasable(0, usize::from(X), 0o77772);
    run(&mut cpu, 2);
    assert_eq!(cpu.a(), 0);
    assert_eq!(cpu.l(), 1);
}

#[test]
fn ts_z_with_overflow_jumps_without_skipping() {
    let mut cpu = agc(&[ts(reg::Z)], &[]);
    cpu.poke(reg::A, 0o040123);
    run(&mut cpu, 1);
    assert_eq!(cpu.z(), 0o124, "to 0123, B fetched");
    assert_eq!(cpu.a(), 1);
}

#[test]
fn das_on_l_and_q_keeps_the_high_sum_in_l() {
    // DAS L: the pair L,Q (address field 2, next to DDOUBL's 1).
    let mut cpu = agc(&[das(reg::L)], &[]);
    cpu.poke(reg::A, 3);
    cpu.poke(reg::L, 4);
    cpu.poke(reg::Q, 5);
    run(&mut cpu, 1);
    assert_eq!(cpu.q(), 4 + 5);
    assert_eq!(cpu.l(), 3 + 4);
    assert_eq!(cpu.a(), 0);
}

#[test]
fn only_reading_instructions_leave_the_editing_registers_alone() {
    // MASK, INDEX, MP and DV read CYR without cycling it again; CA does cycle it.
    let mut cpu = agc(
        &[mask(reg::CYR), index(reg::CYR), ca(0o4100), ca(reg::CYR)],
        &[0, 0],
    );
    cpu.poke(reg::CYR, 2);
    cpu.poke(reg::A, 0o77777);
    run(&mut cpu, 1);
    assert_eq!(cpu.peek(reg::CYR), 2);
    run(&mut cpu, 2);
    assert_eq!(cpu.peek(reg::CYR), 2);
    run(&mut cpu, 1);
    assert_eq!(cpu.a(), 2);
    assert_eq!(cpu.peek(reg::CYR), 1);
    // DIM of −0 writes nothing back: EDOP keeps it.
    let mut cpu = agc(&[EXTEND, dim(reg::EDOP)], &[]);
    cpu.set_erasable(0, usize::from(reg::EDOP), 0o77777);
    run(&mut cpu, 2);
    assert_eq!(cpu.erasable(0, usize::from(reg::EDOP)), 0o77777);
}

#[test]
fn an_indexed_resume_resumes() {
    // INDEX X (+0); INDEX 17 → RESUME, back to ZRUPT with BRUPT.
    let mut cpu = agc(&[index(X), RESUME], &[]);
    cpu.poke(reg::ZRUPT, 0o4101);
    cpu.poke(reg::BRUPT, tcf(0o4000));
    run(&mut cpu, 2);
    assert_eq!(cpu.z(), 0o4101);
    assert_eq!(cpu.b(), tcf(0o4000));
}

#[test]
fn channels_13_33_and_77_take_writes_their_own_way() {
    let mut cpu = agc(
        &[
            EXTEND,
            write(0o13),
            EXTEND,
            write(0o33),
            EXTEND,
            write(0o77),
        ],
        &[],
    );
    cpu.set_channel(0o33, 0o1234);
    cpu.poke(reg::A, MINUS_ZERO16);
    run(&mut cpu, 2);
    assert_eq!(cpu.channel(0o13), 0o43777, "trap enables are write-only");
    cpu.poke(reg::A, 0);
    run(&mut cpu, 2);
    assert_eq!(
        cpu.channel(0o33),
        0o77234,
        "the latches reset, the inputs kept"
    );
    cpu.set_channel(0o77, 0o24);
    run(&mut cpu, 2);
    assert_eq!(cpu.channel(0o77), 0, "the restart monitor resets");
}

#[test]
fn edrupt_vectors_to_a_requested_interrupt() {
    let mut cpu = agc(&[EXTEND, EDRUPT], &[]);
    cpu.request(Interrupt::Key1);
    cpu.request(Interrupt::T4);
    run(&mut cpu, 1);
    assert_eq!(run(&mut cpu, 1), 3);
    assert_eq!(cpu.z(), Interrupt::T4.vector() + 1);
    assert!(!cpu.requested(Interrupt::T4) && cpu.requested(Interrupt::Key1));
    assert_eq!(cpu.peek(reg::BRUPT), 0o7000);
}

#[test]
fn edrupt_runs_again_after_the_interrupt_it_was_taken_for() {
    // Luminary099's MAKERUPT: EXTEND at 7754, EDRUPT MAKERUPT (0o7754) after it. Here the
    // EDRUPT is at 4001, T4 pending, and the T4 vector resumes at once.
    let mut program = vec![EXTEND, 0o7754];
    program.resize(0o20, 0);
    program.push(RESUME);
    let mut cpu = agc(&program, &[]);
    cpu.request(Interrupt::T4);
    run(&mut cpu, 2);
    assert_eq!(cpu.z(), Interrupt::T4.vector() + 1);
    assert_eq!(cpu.peek(reg::BRUPT), 0o7754, "the EDRUPT word");
    // Resumed without its EXTEND, the EDRUPT word is TC MAKERUPT.
    run(&mut cpu, 2);
    assert_eq!(cpu.z(), 0o7755);
}

// ----- counters and timers -----

/// A program that loops on INCR X; TCF 4000, neither alarming the TC trap.
fn looping() -> Cpu {
    agc(&[incr(X), tcf(0o4000)], &[])
}

/// Runs a counter sequence on X from `value`.
fn counted(sequence: Sequence, value: u16) -> (Cpu, u16) {
    let mut cpu = looping();
    cpu.set_erasable(0, usize::from(X), value);
    cpu.count(X, sequence);
    assert_eq!(cpu.step(), 1, "a counter steals one memory cycle");
    let x = word::correct(cpu.peek(X));
    (cpu, x)
}

#[test]
fn pinc_and_minc_count_in_ones_complement() {
    assert_eq!(counted(Sequence::Pinc, 0).1, 1);
    assert_eq!(counted(Sequence::Pinc, 0o77777).1, 1, "−0 + 1");
    assert_eq!(counted(Sequence::Pinc, 0o37777).1, 0, "overflow leaves +0");
    assert_eq!(counted(Sequence::Minc, 0).1, 0o77776);
    assert_eq!(
        counted(Sequence::Minc, 0o40000).1,
        0o77777,
        "overflow leaves −0"
    );
}

#[test]
fn pcdu_and_mcdu_count_in_twos_complement() {
    assert_eq!(counted(Sequence::Pcdu, 0o77777).1, 0);
    assert_eq!(counted(Sequence::Pcdu, 0o37777).1, 0o40000);
    assert_eq!(counted(Sequence::Mcdu, 0).1, 0o77777);
}

#[test]
fn dinc_diminishes_toward_zero() {
    assert_eq!(counted(Sequence::Dinc, 3).1, 2);
    assert_eq!(counted(Sequence::Dinc, 0o77774).1, 0o77775);
    assert_eq!(counted(Sequence::Dinc, 0).1, 0);
    assert_eq!(counted(Sequence::Dinc, 0o77777).1, 0o77777);
    // On TIME6, ZOUT requests T6RUPT and disables the counter.
    let mut cpu = looping();
    cpu.set_channel(0o13, 0o40000);
    cpu.count(reg::TIME6, Sequence::Dinc);
    cpu.step();
    assert!(cpu.requested(Interrupt::T6));
    assert_eq!(cpu.channel(0o13), 0);
}

#[test]
fn shinc_and_shanc_shift_serial_bits_in() {
    assert_eq!(counted(Sequence::Shinc, 1).1, 2);
    assert_eq!(counted(Sequence::Shanc, 1).1, 3);
    // Shifting out of INLINK requests UPRUPT; out of RNRAD, RADARUPT.
    for (counter, interrupt) in [(0o45, Interrupt::Uplink), (0o46, Interrupt::Radar)] {
        let mut cpu = looping();
        cpu.set_erasable(0, counter, 0o40000);
        cpu.count(counter as u16, Sequence::Shinc);
        cpu.step();
        assert!(cpu.requested(interrupt));
    }
}

#[test]
fn timer_overflows_carry_or_interrupt() {
    let mut cpu = looping();
    for timer in [reg::TIME1, reg::TIME3, reg::TIME4, reg::TIME5] {
        cpu.set_erasable(0, usize::from(timer), 0o37777);
        cpu.count(timer, Sequence::Pinc);
    }
    run(&mut cpu, 5);
    assert_eq!(cpu.peek(reg::TIME2), 1, "TIME1 carries into TIME2");
    assert!(cpu.requested(Interrupt::T3));
    assert!(cpu.requested(Interrupt::T4));
    assert!(cpu.requested(Interrupt::T5));
}

#[test]
fn the_timers_count_every_10_ms_in_their_phases() {
    // 20 ms: TIME1 and TIME3 at 5 and 15 ms, TIME4 at 2.5 and 12.5, TIME5 at 10 and 20.
    let mut cpu = looping();
    while cpu.pulses() < 20 * 1024 {
        cpu.step();
    }
    run(&mut cpu, 8);
    for timer in [reg::TIME1, reg::TIME3, reg::TIME4, reg::TIME5] {
        assert_eq!(cpu.peek(timer), 2, "{timer:o}");
    }
    assert_eq!(cpu.channel(4), 64, "LOSCALAR: 1/3200 s");
    assert_eq!(cpu.channel(3), 0);
    // TIME6 counts down every 1/1600 s while channel 13 bit 15 enables it.
    let mut cpu = looping();
    cpu.set_erasable(0, usize::from(reg::TIME6), 3);
    cpu.set_channel(0o13, 0o40000);
    while !cpu.requested(Interrupt::T6) {
        cpu.step();
    }
    let time = cpu.pulses() as f64 / 1_024_000.0;
    assert!((0.0018..0.0032).contains(&time), "T6RUPT after {time} s");
}

#[test]
fn hiscalar_counts_loscalar_overflows() {
    let mut cpu = agc(&[tcf(0o4000)], &[]);
    // 5.12 s; the TC trap restarts this loop, which leaves the scaler alone.
    while cpu.pulses() < 5_243_000 {
        cpu.step();
    }
    assert_eq!(cpu.channel(3), 1);
    assert!(cpu.restarts() > 0);
}

// ----- hardware alarms -----

/// Runs until an alarm restarts the computer, at most `seconds`; returns when, in seconds.
fn until_alarm(cpu: &mut Cpu, seconds: f64) -> Option<f64> {
    let limit = (seconds * 1_024_000.0) as u64;
    while cpu.pulses() < limit {
        cpu.step();
        if cpu.restarts() > 0 {
            return Some(cpu.pulses() as f64 / 1_024_000.0);
        }
    }
    None
}

#[test]
fn the_tc_trap_catches_a_loop_of_transfers() {
    let mut cpu = agc(&[ca(X), tcf(0o4002), tcf(0o4001)], &[]);
    run(&mut cpu, 1);
    let time = until_alarm(&mut cpu, 0.1).expect("TC trap");
    assert!(time <= 0.011, "{time} s");
    assert_eq!(cpu.channel(0o77), Alarm::TcTrap.bit());
    assert!(cpu.restart_light());
    assert!(cpu.z() <= 0o4002, "GOJAM: back to 4000");
}

#[test]
fn the_tc_trap_catches_a_program_that_never_transfers() {
    let mut fixed = Box::new([[0; FIXED_WORDS]; FIXED_BANKS]);
    fixed[2].fill(ca(X));
    let mut cpu = Cpu::new(fixed);
    until_alarm(&mut cpu, 0.1).expect("TC trap");
    assert_eq!(cpu.channel(0o77), Alarm::TcTrap.bit());
}

#[test]
fn the_rupt_lock_catches_an_endless_interrupt_and_no_interrupt() {
    // An interrupt routine that never resumes.
    let mut fixed = Box::new([[0; FIXED_WORDS]; FIXED_BANKS]);
    fixed[2][..2].copy_from_slice(&[incr(X), tcf(0o4000)]);
    fixed[2][0o14..0o16].copy_from_slice(&[incr(Y), tcf(0o4014)]);
    let mut cpu = Cpu::new(fixed);
    cpu.request(Interrupt::T3);
    let time = until_alarm(&mut cpu, 1.0).expect("rupt lock");
    assert!((0.14..=0.3).contains(&time), "{time} s");
    assert_eq!(cpu.channel(0o77), Alarm::RuptLock.bit());
    // A program that never takes an interrupt: INHINT, then the loop.
    let mut cpu = agc(&[4, incr(X), tcf(0o4001)], &[]);
    until_alarm(&mut cpu, 1.0).expect("no interrupt");
    assert_eq!(cpu.channel(0o77), Alarm::RuptLock.bit());
}

/// A program taking T3RUPT every 10 ms; `newjob` makes its main loop read NEWJOB.
fn interrupted(newjob: bool) -> Cpu {
    let mut fixed = Box::new([[0; FIXED_WORDS]; FIXED_BANKS]);
    let work = if newjob { ca(NEWJOB) } else { incr(X) };
    fixed[2][..4].copy_from_slice(&[ca(0o4100), ts(reg::TIME3), work, tcf(0o4002)]);
    fixed[2][0o14..0o17].copy_from_slice(&[ca(0o4100), ts(reg::TIME3), RESUME]);
    // DOWNRUPT, every 20 ms, only resumes.
    fixed[2][0o40] = RESUME;
    fixed[2][0o100] = 0o37777;
    Cpu::new(fixed)
}

#[test]
fn the_night_watchman_wants_newjob_looked_at() {
    let mut cpu = interrupted(false);
    let time = until_alarm(&mut cpu, 2.0).expect("night watchman");
    assert!((0.64..=1.3).contains(&time), "{time} s");
    assert_eq!(cpu.channel(0o77), Alarm::NightWatchman.bit());
    // Reading NEWJOB keeps it quiet; so does nothing else.
    let mut cpu = interrupted(true);
    assert_eq!(until_alarm(&mut cpu, 3.0), None);
    // Peeking at it from outside does not count.
    let mut cpu = interrupted(false);
    while cpu.pulses() < 1_400_000 {
        let _ = cpu.peek(NEWJOB);
        cpu.step();
    }
    assert_eq!(cpu.restarts(), 1);
}

#[test]
fn a_gojam_clears_the_outputs_and_keeps_where_it_was() {
    let mut cpu = agc(&[ca(X), tcf(0o4002), tcf(0o4001)], &[]);
    for channel in [0o5, 0o6, 0o7, 0o10, 0o11, 0o12, 0o13, 0o14, 0o34, 0o35] {
        cpu.set_channel(channel, 0o100);
    }
    until_alarm(&mut cpu, 0.1).expect("TC trap");
    for channel in [0o5, 0o6, 0o10, 0o11, 0o12, 0o13, 0o14, 0o34, 0o35] {
        assert_eq!(cpu.channel(channel), 0, "channel {channel:o}");
    }
    assert_eq!(cpu.channel(0o7), 0o100, "SUPERBNK is kept");
    assert!(matches!(cpu.q(), 0o4002 | 0o4003), "Q: where it was");
    // Channel 11 bit 10 puts the RESTART light out.
    let mut fixed = Box::new([[0; FIXED_WORDS]; FIXED_BANKS]);
    fixed[2][..3].copy_from_slice(&[ca(0o4100), EXTEND, write(0o11)]);
    fixed[2][0o100] = 0o1000;
    let mut cpu = Cpu::new(fixed);
    cpu.alarm(Alarm::TcTrap);
    assert!(cpu.restart_light());
    run(&mut cpu, 3);
    assert!(!cpu.restart_light());
}

#[test]
fn downrupt_comes_every_20_ms() {
    // INHINT (the request stays pending), then a loop (CA A, not to trip the TC trap).
    let mut cpu = agc(&[4, 0o30000, tcf(0o4001)], &[]);
    let mut at = vec![];
    while at.len() < 3 {
        cpu.step();
        if cpu.requested(Interrupt::Downlink) {
            at.push(cpu.cycles());
            cpu.restart();
        }
    }
    // The first 20 ms after power on; a GOJAM does not stop the telemetry.
    assert!((1_707..1_712).contains(&at[0]), "{at:?}");
    assert!((1_700..1_712).contains(&(at[1] - at[0])), "{at:?}");
    assert!((1_700..1_712).contains(&(at[2] - at[1])), "{at:?}");
}
