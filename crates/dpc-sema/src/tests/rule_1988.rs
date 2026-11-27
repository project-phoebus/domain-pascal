//! Apollo's 1988-10 record alignment rule (`TypeTable::raised`,
//! `TypeTable::stride`), on with `--compiler-date` of 1988-10-04 or later
//! only.  Expected numbers from the /com images, Reported by ../source
//! (evidence/com/record-survey.md, evidence/com/cmf/cmf.codegen.md,
//! evidence/com/rwmt/rwmt.codegen.md).

use super::*;

/// `module m; <body>` analysed with `--compiler-date` `date` (YYYYMMDD).
fn dated(date: Option<u32>, body: &str) -> Program {
    let opts = crate::Options {
        compiler_date: date,
        ..crate::Options::default()
    };
    analyze_src_with(&format!("module m;\n{body}"), &M68kAbi, &opts)
        .unwrap_or_else(|e| panic!("unexpected errors: {e:#?}"))
}

/// cmf's link date (COFF header).
const CMF: Option<u32> = Some(19890728);

fn stride(p: &Program, name: &str) -> u32 {
    p.types.stride(ty(p, name))
}

/// /com/cmf's records (com/cmf/cmf.ins.pas, cmf_subs.pas, without the
/// `%natural_alignment` stand-in for pos_t): stream_$sk_t is SR10.2's
/// `array[1..3] of integer32`.
const CMF_TYPES: &str = "type
  sk_t = array[1..3] of integer32;
  line_t = array[1..1024] of char;
  pos_t = record line: 0..2147483647; key: sk_t; eof: boolean; end;
  fd_t = record
    cur, start, mark, save, spare: pos_t;
    spare_n: integer32;
    buf_ptr: univ_ptr;
    line_ptr: ^line_t;
    strm: integer;
    len: 0..1024;
    buf: line_t;
    letter: char;
  end;
  out_t = record pos: pos_t; save: pos_t; strm: integer; end;
  fds_t = array[1..5] of fd_t;
  places_t = array[1..5] of pos_t;
";

/// The image: pos_t copied as 18 bytes (0x8926: four `move.l`, a
/// `move.w`), 0x14 apart in fd_t, out_t and an array; spare_n at 0x64;
/// fd_t 0x476 bytes by the word rules, its array's stride 0x478 (`muls.w
/// #0x478`; 5 x 0x478 from data +0x438 to +0x1A90).
#[test]
fn cmf_pos_t_on_longwords() {
    let p = dated(CMF, CMF_TYPES);
    assert_eq!(size(&p, "pos_t"), 18);
    assert_eq!(stride(&p, "pos_t"), 20);
    for (f, off) in [
        ("cur", 0),
        ("start", 0x14),
        ("mark", 0x28),
        ("save", 0x3C),
        ("spare", 0x50),
        ("spare_n", 0x64),
        ("buf_ptr", 0x68),
        ("line_ptr", 0x6C),
        ("strm", 0x70),
        ("len", 0x72),
        ("buf", 0x74),
        ("letter", 0x474),
    ] {
        assert_eq!(offset(&p, "fd_t", f), off, "fd_t.{f}");
    }
    assert_eq!(size(&p, "fd_t"), 0x476);
    assert_eq!(stride(&p, "fd_t"), 0x478);
    assert_eq!(size(&p, "fds_t"), 5 * 0x478);
    assert_eq!(offset(&p, "out_t", "save"), 0x14);
    assert_eq!(offset(&p, "out_t", "strm"), 0x28);
    assert_eq!(size(&p, "places_t"), 100);
    // Raised as fields and elements, word-sized freestanding objects keep
    // their alignment.
    assert_eq!(p.types.get(ty(&p, "pos_t")).align, 4);
}

/// Without a date, or with one before 1988-10-04, the word rules: no
/// change for the kernel (built without `--compiler-date`).
#[test]
fn cmf_pos_t_by_the_word_rules_before_the_change() {
    for date in [None, Some(19880601), Some(19881003)] {
        let p = dated(date, CMF_TYPES);
        assert_eq!(size(&p, "pos_t"), 18);
        assert_eq!(stride(&p, "pos_t"), 18);
        assert_eq!(offset(&p, "fd_t", "start"), 0x12);
        assert_eq!(offset(&p, "fd_t", "spare_n"), 0x5A);
        assert_eq!(offset(&p, "fd_t", "letter"), 0x46A);
        assert_eq!(size(&p, "fd_t"), 0x46C);
        assert_eq!(stride(&p, "fd_t"), 0x46C);
        assert_eq!(offset(&p, "out_t", "strm"), 0x24);
        assert_eq!(size(&p, "places_t"), 90);
    }
    let p = dated(Some(19881004), CMF_TYPES);
    assert_eq!(stride(&p, "pos_t"), 20);
}

/// An array index scales by the stride, the element keeps its own size
/// (a copy of `fd[i].save` is 18 bytes).
#[test]
fn index_scales_by_the_stride() {
    let p = dated(
        CMF,
        &format!(
            "{CMF_TYPES}
var fd: fds_t; here: pos_t;
procedure q(i: integer);
begin here := fd[i].save; end;"
        ),
    );
    let r = routine(&p, "q");
    let body = format!("{:?}", r.body);
    assert!(body.contains("elem_size: 1144"), "{body}");
    assert!(!body.contains("elem_size: 1142"), "{body}");
}

/// SR10.2 /sys/ins/name.ins.pas: `name_$canonical_dir_entry_t =
/// [ALIGNED(2)] RECORD ...` has sizeof 0x116 = 278 in /com/pst's rem_proc2
/// (cell 0xAD80); the reference's rule (Figure 3-21, ref 3.15.6.2 p.
/// 3-67) pads it to 280, as dpc does without a date.
#[test]
fn aligned_2_record_keeps_its_even_end() {
    let src = "type
  entry_t = [ALIGNED(2)] RECORD
    entnxt, enttype: 0..65535;
    reserved1, reserved2, reserved3, enthandle: integer32;
    entlen: 0..65535;
    entname: array[1..255] of char;
  END;
  holder_t = record w: integer; e: entry_t; z: integer; end;
";
    let p = dated(CMF, src);
    assert_eq!(size(&p, "entry_t"), 278);
    assert_eq!(stride(&p, "entry_t"), 280);
    assert_eq!(offset(&p, "holder_t", "e"), 4);
    assert_eq!(offset(&p, "holder_t", "z"), 4 + 280);
    let p = dated(None, src);
    assert_eq!(size(&p, "entry_t"), 280);
    assert_eq!(stride(&p, "entry_t"), 280);
    assert_eq!(offset(&p, "holder_t", "e"), 4);
    // Under the rule an array of them has the stride 280; without it, its
    // elements are 280 bytes already.
    let p = dated(
        CMF,
        &format!("{src}  entries_t = array[1..3] of entry_t;\n"),
    );
    assert_eq!(size(&p, "entries_t"), 840);
}

/// /com/rwmt (1989-04): the library's tfp_$vol_info_t and
/// tfp_$file_info_t (../source com/ins/tfp.ins.pas) have char arrays at
/// odd offsets: owner +9 (`pea (0x161,A5)`), file_set_id +0x11,
/// system_code +0x2D, record_format +0x3A.
#[test]
fn rwmt_char_arrays_at_odd_offsets() {
    let src = "type
  vol_t = record
    unit: integer;
    vol_id: array[1..6] of char;
    access: char;
    owner: array[1..14] of char;
    device: integer;
  end;
  file_t = record
    file_id: array[1..17] of char;
    file_set_id: array[1..6] of char;
    file_section: 0..65535;
    file_sequence: 0..65535;
    generation: 0..65535;
    generation_version: 0..65535;
    create_date, exp_date: array[1..3] of integer;
    file_access: char;
    system_code: array[1..13] of char;
    record_format: char;
    block_length: 0..2147483647;
  end;
  r = record a: integer; b: array[1..6] of char; c: char;
    d: packed array[1..14] of char; end;
";
    let p = dated(Some(19890405), src);
    assert_eq!(offset(&p, "vol_t", "access"), 8);
    assert_eq!(offset(&p, "vol_t", "owner"), 9);
    assert_eq!(offset(&p, "vol_t", "device"), 0x18);
    assert_eq!(offset(&p, "file_t", "file_set_id"), 0x11);
    assert_eq!(offset(&p, "file_t", "file_section"), 0x18);
    assert_eq!(offset(&p, "file_t", "file_access"), 0x2C);
    assert_eq!(offset(&p, "file_t", "system_code"), 0x2D);
    assert_eq!(offset(&p, "file_t", "record_format"), 0x3A);
    assert_eq!(offset(&p, "file_t", "block_length"), 0x3C);
    assert_eq!(offset(&p, "r", "d"), 9);
    // The same without a date and before 1988-10: char arrays at odd
    // offsets in every era (Reported by ../source: SR9.7's /com/rwmt,
    // module 1987-10-13, owner at A5+0x165; SR9.7-compat /com/rbak, linked
    // 1988-04-08, owner at A5+0x1679).
    for date in [None, Some(19870101)] {
        let p = dated(date, src);
        assert_eq!(offset(&p, "vol_t", "owner"), 9);
        assert_eq!(offset(&p, "file_t", "file_set_id"), 0x11);
        assert_eq!(offset(&p, "file_t", "system_code"), 0x2D);
        assert_eq!(offset(&p, "file_t", "record_format"), 0x3A);
        assert_eq!(offset(&p, "r", "d"), 9);
    }
}

/// Not raised: packed records (uid_$t at 2 mod 4 in /com/pst and the
/// kernel), a record with `[ALIGNED(1)]` (time_$clock_t, a format record),
/// a record whose longword is not naturally aligned, a record of words.
#[test]
fn records_the_rule_leaves_alone() {
    let src = "type
  uid_t = packed record high: integer32; low: integer32; end;
  clock_t = [aligned(1)] record high: integer32; low: integer; end;
  odd_long_t = record w: integer; l: integer32; end;
  words_t = record a, b, c: integer; end;
  h = record w: integer; u: uid_t; c: clock_t; o: odd_long_t; x: words_t; end;
  uids_t = array[1..3] of uid_t;
  clocks_t = array[1..3] of clock_t;
  odds_t = array[1..3] of odd_long_t;
";
    for date in [None, CMF] {
        let p = dated(date, src);
        assert_eq!(offset(&p, "h", "u"), 2);
        assert_eq!(offset(&p, "h", "c"), 10);
        assert_eq!(offset(&p, "h", "o"), 16);
        assert_eq!(offset(&p, "h", "x"), 22);
        assert_eq!(size(&p, "h"), 28);
        assert_eq!(size(&p, "uids_t"), 24);
        assert_eq!(size(&p, "clocks_t"), 18);
        assert_eq!(size(&p, "odds_t"), 18);
        for t in ["uid_t", "clock_t", "odd_long_t", "words_t"] {
            assert_eq!(stride(&p, t), size(&p, t), "{t}");
        }
    }
}

/// A record that holds a raised record at a multiple of 4 is raised in
/// turn (the survey's nested longwords); an array of raised records is
/// 4-aligned as a field (not observed: its elements could not all be
/// otherwise).
#[test]
fn nested_raised_records() {
    let p = dated(
        CMF,
        "type
  inner_t = record l: integer32; c: char; end;
  outer_t = record i: inner_t; w: integer; end;
  h = record w: integer; o: outer_t; z: char; end;
  ha = record w: integer; a: array[1..2] of inner_t; z: char; end;
",
    );
    assert_eq!(size(&p, "inner_t"), 6);
    assert_eq!(stride(&p, "inner_t"), 8);
    assert_eq!(offset(&p, "outer_t", "w"), 8);
    assert_eq!(size(&p, "outer_t"), 10);
    assert_eq!(stride(&p, "outer_t"), 12);
    assert_eq!(offset(&p, "h", "o"), 4);
    assert_eq!(offset(&p, "h", "z"), 16);
    assert_eq!(offset(&p, "ha", "a"), 4);
    assert_eq!(offset(&p, "ha", "z"), 20);
}

/// An alignment attribute on an array field of raised records wins over
/// the 1988-10 rule (Reported by ../source: SR10.2 /com/ld's
/// ios_dir_trait.pas, PRISM 8.7(226), `ops: [aligned(1)] array[1..11] of
/// record uid: uid_$t; unimp: univ_ptr end` at +0x0A in the image's
/// trait record); the element keeps its stride.
#[test]
fn aligned_array_of_raised_records_stays_on_its_word() {
    let p = dated(
        CMF,
        "type
  uid_t = record hi, lo: integer32 end;
  t = record
    op_cnt: integer;
    trait_uid: [aligned(1)] uid_t;
    ops: [aligned(1)] array[1..11] of record uid: uid_t; unimp: univ_ptr end;
  end;
",
    );
    assert_eq!(offset(&p, "t", "trait_uid"), 2);
    assert_eq!(offset(&p, "t", "ops"), 0x0A);
}
