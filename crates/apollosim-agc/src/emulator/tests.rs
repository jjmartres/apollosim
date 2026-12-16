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
fn an_indexed_tc_6_is_not_extend() {
    // X = 6: INDEX X; TC 0 → TC 6, a real transfer to address 6.
    let mut cpu = agc(&[index(X), tc(0)], &[]);
    cpu.set_erasable(0, usize::from(X), 6);
    run(&mut cpu, 2);
    assert!(!cpu.extracode());
    assert_eq!(cpu.z(), 0o7);
    assert_eq!(cpu.q(), 0o4002);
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
    fixed[2][..6].copy_from_slice(&[INHINT, RELINT, EXTEND, read(0o30), ad(reg::A), ts(X)]);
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
    // With no timer counting yet, the restart ends in the Executive's idle loop: a few
    // addresses, over and over.
    while cpu.cycles() < 1_500_000 {
        cpu.step();
    }
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..20_000 {
        seen.insert((cpu.bb(), cpu.z()));
        cpu.step();
    }
    assert!(seen.len() < 32, "{} addresses", seen.len());
    assert!(!cpu.inhibited() && !cpu.in_interrupt());
}
