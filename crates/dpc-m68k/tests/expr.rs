//! Expressions end to end from Pascal source (codegen-patterns 5.2, 8,
//! 3): what is selected, and what is reported as not supported yet.
use dpc_m68k::emit::{emit, Options};
use dpc_syntax::preprocess::{preprocess, Options as PpOptions};
use dpc_syntax::SourceMap;

/// Compile `src` to assembly lines without comments and blank lines, or
/// the rendered diagnostics.
fn compile(src: &str) -> Result<Vec<String>, Vec<String>> {
    let mut sm = SourceMap::new();
    let f = sm.add("t.pas", src.to_string());
    let pp = preprocess(&mut sm, f, &PpOptions::default());
    assert!(!pp.has_errors(), "preprocessor errors");
    let unit = dpc_syntax::parser::parse(&pp.tokens).expect("parses");
    let render = |ds: Vec<dpc_syntax::Diagnostic>| -> Vec<String> {
        ds.iter().map(|d| d.render(&sm, "dpc")).collect()
    };
    let program = dpc_sema::analyze(&unit, &dpc_m68k::M68k::default()).map_err(render)?;
    let module = dpc_ir::lower(&program).map_err(render)?;
    let asm = emit(&module, "t.pas", &Options::default()).map_err(render)?;
    Ok(asm
        .lines()
        .map(|l| l.split('|').next().unwrap().trim().to_string())
        .filter(|l| !l.is_empty())
        .collect())
}

const DECLS: &str = "module m;
type
  pinteger = 0..65535;
  idx_t = 0..63;
  rec = record a: integer32; b: integer; end;
  s16 = set of 0..15;
  cbuf = array[1..8] of char;
  ibuf = array[1..8] of integer;
  pbuf = record n: integer; cs: ^cbuf; end;
var
  ss: extern s16;
  w: extern integer;
  wi, wi2: extern idx_t;
  l: extern integer32;
  u: extern pinteger;
  ws: array[1..8] of integer;
  xs: extern array[1..8] of integer;
  xrs: extern array[1..8] of record a, b, c: integer32; end;
  xws: extern array[1..8] of record a, b: integer; end;
  xbs: extern array[1..8] of record a: integer32; z: array[1..13] of integer32; end;
  pp: extern univ_ptr;
  cp: extern ^cbuf;
  ip: extern ^ibuf;
  pb: extern ^pbuf;
  xh: extern array[100..107] of integer;
  xsr: extern record n: integer; a: array[1..8] of integer; end;
  rs: array[1..8] of rec;
  vs: extern [volatile] array[1..8] of integer;
function f(x: integer): integer; options(val_param, extern);
procedure g(n: integer; var c: integer); options(val_param, extern);
";

/// The body lines of routine `t`, after its `link`, up to its `unlk`.
fn body(routine: &str) -> Vec<String> {
    let lines = compile(&format!("{DECLS}{routine}")).unwrap();
    let start = lines.iter().position(|l| l == "T:").unwrap() + 2;
    let end = start
        + lines[start..]
            .iter()
            .position(|l| l.starts_with("unlk"))
            .unwrap();
    lines[start..end].to_vec()
}

fn error(routine: &str) -> String {
    let e = compile(&format!("{DECLS}{routine}")).unwrap_err();
    assert_eq!(e.len(), 1, "{e:?}");
    e[0].clone()
}

/// Multiplication by a constant (codegen-patterns 8): shifts and adds for
/// 2^s (2^k +- 1), `mulu.w` for odd parts of four bits or more.
#[test]
fn constant_multiplication_forms() {
    let mul = |c: u32| {
        body(&format!(
            "function t: integer; internal;\nbegin\n  t := w * {c};\nend;\n"
        ))
    };
    // x2, x8, x256 (one shift of 8), x1024 (8 then 2: 0xE02AA6).
    assert_eq!(mul(2)[1], "add.w\t%d0,%d0");
    assert_eq!(mul(8)[1], "lsl.w\t#3,%d0");
    assert_eq!(mul(1024)[1..], ["lsl.w\t#8,%d0", "lsl.w\t#2,%d0"]);
    // x5 (0xE00CCA), x72 (0xE6C072), x60 (0xE5AB74).
    assert_eq!(
        mul(5)[1..],
        ["move.w\t%d0,%d1", "lsl.w\t#2,%d1", "add.w\t%d1,%d0"]
    );
    assert_eq!(
        mul(72)[1..],
        [
            "lsl.w\t#3,%d0",
            "move.w\t%d0,%d1",
            "lsl.w\t#3,%d1",
            "add.w\t%d1,%d0"
        ]
    );
    assert_eq!(
        mul(60)[1..],
        [
            "lsl.w\t#2,%d0",
            "move.w\t%d0,%d1",
            "neg.w\t%d0",
            "lsl.w\t#4,%d1",
            "add.w\t%d1,%d0"
        ]
    );
    // x150: odd part 75, four bits; `muls.w` of an `integer` (Reported by
    // ../source: SMD_$FREE_HDM, SAU5, `muls.w #219`).
    assert_eq!(mul(150)[1], "muls.w\t#0x96,%d0");
}

#[test]
fn record_array_elements() {
    // 6-byte records: x6 = 2 x 3; the array's offset (16), the field's (4)
    // and the lower bound (-6) folded into the displacement.
    assert_eq!(
        body("function t: integer; internal;\nbegin\n  t := rs[wi].b;\nend;\n"),
        [
            "move.w\t(WI).l,%d0",
            "add.w\t%d0,%d0",
            "move.w\t%d0,%d1",
            "add.w\t%d1,%d1",
            "add.w\t%d1,%d0",
            "move.w\t(0xe,%a5,%d0.w),%d0",
        ]
    );
}

#[test]
fn unsupported_expressions() {
    let cases: &[(&str, &str)] = &[
        // Odd part 13 other than x26 (0xE71BBA): no site.
        ("t := w * 13;", "odd part 13"),
        // The constant first with another unit's variable: no site.
        (
            "t := w * 44;",
            "another unit's variable, an array element",
        ),
        // M$ARITH with a word argument and a computed operand: the pad is
        // scheduled into the computation (CAL_$WEEKDAY 0xE686B0).
        (
            "t := (l + 9) div 12;",
            "a word argument and a computed operand",
        ),
        // An unsigned `mod` by a power of two: mask or division?
        ("t := u mod 4;", "unsigned `mod` by a power of two"),
        // A signed `M$OIS$WLW' remainder used as a longword: no site.
        (
            "t := l mod w;",
            "a signed `mod` by a word used as a longword",
        ),
        // Both operands of an M$ARITH call computed: order not settled.
        ("t := (l + 1) * (l - 1);", "both operands computed"),
        // Two elements of other units' arrays in one statement
        // (FIM_$ACKNOWLEDGE 0xE0A994: not modelled).
        ("t := xs[w] + xs[w];", "two elements of other units' arrays"),
        // `xor' of a variable and a constant: not seen on a word.
        ("t := xor(w, 4);", "`!`/`xor` of a variable and a constant"),
    ];
    for (stmt, want) in cases {
        let e = error(&format!(
            "function t: integer32; internal;\nbegin\n  {stmt}\nend;\n"
        ));
        assert!(e.contains(want), "{stmt}: {e}");
    }
    // rshft of a signed word (ref p. 4-171; owner's ruling,
    // reference-clarifications "Lshft of a 16-bit operand"): expanded by
    // its sign and shifted in 32 bits, the low word the result (PEB_'s
    // module-local 0xE31DEA `ext.l D1; lsr.l #7,D1`).
    assert_eq!(
        body("function t: integer; internal;\nbegin\n  t := rshft(w, 2);\nend;\n"),
        ["move.w\t(W).l,%d0", "ext.l\t%d0", "lsr.l\t#2,%d0"]
    );
    // `in' as a value with an element whose type reaches beyond the set
    // (no site, codegen-patterns 5.1).
    let e = error("function t: boolean; internal;\nbegin\n  t := w in ss;\nend;\n");
    assert!(
        e.contains("an element whose type reaches beyond the set"),
        "{e}"
    );
}

/// Scalings and products by a constant of 1..127 done with a multiply
/// (codegen-patterns 5.2, 8; bead domain-pascal-r3yy;
/// `tools/arithsurvey.py scale`): the constant first, `moveq #c,Dn;
/// mul<s>.w x,Dn` (TPAD_$SET_UNIT_MODE 0xE69824 `moveq #44,D2; mulu.w
/// (A4),D2`); 128 and more: `mul<s>.w #c` on the loaded value.
/// Two calls in one statement: an operator on two results keeps the first
/// in a frame temporary (codegen-patterns 1.1; bead domain-pascal-r9sq;
/// XNS_ERROR_$SEND 0xE17AAC).
#[test]
fn two_calls_in_one_statement() {
    // The slot is below the 4 bytes an `internal` routine reserves.
    let src = "function t: integer; internal;\nbegin\n  t := f(w) + f(w);\nend;\n";
    assert_eq!(
        body(src),
        [
            "subq.l\t#2,%sp",
            "move.w\t(W).l,-(%sp)",
            "jsr\t(F).l",
            "addq.w\t#4,%sp",
            "move.w\t%d0,(-8,%fp)",
            "subq.l\t#2,%sp",
            "move.w\t(W).l,-(%sp)",
            "jsr\t(F).l",
            "add.w\t(-8,%fp),%d0",
        ]
    );
    // A comparison of two results: best effort, refused under `--strict`.
    assert!(error("function t: boolean; internal;\nbegin\n  t := f(w) = f(w);\nend;\n")
        .contains("calls"));
    // An M$ARITH result stored into a by-address argument's temporary
    // compiles under `--strict`, as before (review of the bead, S1).
    let b = body(
        "procedure h(in v: integer32); extern;\nprocedure t; internal;\nbegin\n  h(l * l);\nend;\n",
    );
    assert!(b.contains(&"pea\t(-8,%fp)".to_string()), "{b:?}");
    // Two M$ARITH results, the same (/lib/gprlib 0x197C8).
    let b = body("function t: integer32; internal;\nbegin\n  t := l * l + l * l;\nend;\n");
    assert!(b.contains(&"move.l\t%d0,(-0xc,%fp)".to_string()), "{b:?}");
    assert_eq!(b.last().unwrap(), "add.l\t(-0xc,%fp),%d0", "{b:?}");
    let strict = dpc_syntax::diag::set_strict(false);
    // A call among another call's arguments: made where its argument is
    // pushed and popped at once (PROC2_$SIGNAL_PGROUP_OS 0xE3F296).
    assert_eq!(
        body("function t: integer; internal;\nbegin\n  t := f(f(w));\nend;\n"),
        [
            "subq.l\t#2,%sp",
            "subq.l\t#2,%sp",
            "move.w\t(W).l,-(%sp)",
            "jsr\t(F).l",
            "addq.w\t#4,%sp",
            "move.w\t%d0,-(%sp)",
            "jsr\t(F).l",
        ]
    );
    dpc_syntax::diag::set_strict(strict);
}

#[test]
fn products_with_the_constant_first() {
    let src = |routine: &str| {
        format!(
            "module m;
type
  ix_t = 0..7;
  c44 = record a: integer; pad: array[1..20] of integer; z: integer; end;
  c84 = record a: integer; pad: array[1..41] of integer; end;
  c26 = record a: integer; pad: array[1..12] of integer; end;
  c336 = record a: integer; pad: array[1..167] of integer; end;
  pinteger = 0..65535;
var
  cfgs: array[1..8] of c44;
  c84s: array[0..7] of c84;
  c26s: array[0..7] of c26;
  c336s: array[0..7] of c336;
  k: integer;
  pk: pinteger;
  kx: 0..63;
  cs: array[0..255] of c44;
  ks: array[1..4] of integer;
{routine}"
        )
    };
    let body = |routine: &str| {
        let lines = compile(&src(routine)).unwrap();
        let start = lines.iter().position(|l| l == "T:").unwrap() + 2;
        let end = start
            + lines[start..]
                .iter()
                .position(|l| l.starts_with("movea.l\t(-8,%fp),%a5") || l.starts_with("unlk"))
                .unwrap();
        lines[start..end].to_vec()
    };
    let error = |routine: &str| {
        let e = compile(&src(routine)).unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        e[0].clone()
    };
    // A by-address parameter, its slot loaded after the `moveq'
    // (TPAD_$INQUIRE_UNIT 0xE6999C..0xE699A2); `.w': `mulu.w'.
    assert_eq!(
        body("function t(in u: integer): integer;\nbegin\n  t := cfgs[u].z;\nend;\n"),
        [
            "pea\t(%a5)",
            "lea\t(.Ldata).l,%a5",
            "moveq\t#0x2c,%d0",
            "movea.l\t(8,%fp),%a0",
            "mulu.w\t(%a0),%d0",
            "move.w\t(-2,%a5,%d0.w),%d0",
        ]
    );
    // A unit variable, an `integer`: `muls.w` and `.l` (TPAD_$DATA
    // 0xE691CA).  The others here: a by-address or subrange index.
    assert_eq!(
        body("function t: integer;\nbegin\n  t := cfgs[k].a;\nend;\n")[2..],
        [
            "moveq\t#0x2c,%d0",
            "muls.w\t(0xf50,%a5),%d0",
            "move.w\t(-0x2c,%a5,%d0.l),%d0",
        ]
    );
    // A by-value parameter, loaded first (module-local 0xE383B0 at
    // 0xE383C8 `move.w (12,A6),D2; moveq #100,D0; mulu.w D2,D0'); ×84,
    // odd part 21.
    assert_eq!(
        body("function t(i: ix_t): integer;\n  options(val_param);\nbegin\n  t := c84s[i].a;\nend;\n")[2..],
        [
            "move.w\t(8,%fp),%d0",
            "moveq\t#0x54,%d1",
            "mulu.w\t%d0,%d1",
            "lea\t(0,%a5,%d1.w),%a0",
            "move.w\t(0x160,%a0),%d0",
        ]
    );
    // ×336 (odd part 21): `muls.w #c' on the loaded `integer`.
    assert_eq!(
        body("function t: integer;\nbegin\n  t := c336s[k].a;\nend;\n")[2..4],
        ["move.w\t(0xf50,%a5),%d0", "muls.w\t#0x150,%d0"]
    );
    // A computed index (a zero-extended byte): in place (RIP_$BROADCAST
    // 0xE872F8 `mulu.w #92,D5').
    assert_eq!(
        body("function t(c: char): integer;\n  options(val_param);\nbegin\n  t := cs[ord(c)].a;\nend;\n")
            .iter()
            .filter(|l| l.starts_with("mul") || l.starts_with("moveq"))
            .collect::<Vec<_>>(),
        ["mulu.w\t#0x2c,%d0"]
    );
    // Word and longword products of a signed word: `muls.w' (0xE458D2;
    // TPAD_$DATA 0xE691D0).
    assert_eq!(
        body("function t: integer;\nbegin\n  t := k * 44;\nend;\n")[2..],
        ["moveq\t#0x2c,%d0", "muls.w\t(0xf50,%a5),%d0"]
    );
    assert_eq!(
        body("function t: integer32;\nbegin\n  t := k * 44;\nend;\n")[2..],
        ["moveq\t#0x2c,%d0", "muls.w\t(0xf50,%a5),%d0"]
    );
    // ×26 (odd part 13): bit by bit, the image's form at NETLOG_$LOG_IT
    // 0xE71BBA..0xE71BC4 (bead domain-pascal-h4ba).
    assert_eq!(
        body("function t: integer;\nbegin\n  t := c26s[kx].a;\nend;\n"),
        [
            "pea\t(%a5)",
            "lea\t(.Ldata).l,%a5",
            "move.w\t(0xf54,%a5),%d0",
            "add.w\t%d0,%d0",
            "move.w\t%d0,%d1",
            "lsl.w\t#2,%d1",
            "add.w\t%d1,%d0",
            "add.w\t%d1,%d1",
            "add.w\t%d1,%d0",
            "lea\t(0,%a5,%d0.w),%a0",
            "move.w\t(0x400,%a0),%d0",
        ]
    );
    // Refused: an unsigned word product (no site); an index read from an
    // array element (no site).
    assert!(
        error("function t: integer;\nbegin\n  t := pk * 44;\nend;\n")
            .contains("a word product of a `0..65535` variable")
    );
    assert!(
        error("function t: integer;\nbegin\n  t := cfgs[ks[k]].a;\nend;\n")
            .contains("another unit's variable, an array element")
    );
    // A computed value: in its register, then the constant (a mask,
    // HINT_$GET_HINTS 0xE4998E..0xE4999A, 0xE49A68; a difference, 0xE458D2).
    let mask = body("function t: integer; internal;\nbegin\n  t := (k & 7) * 84;\nend;\n");
    assert!(mask.contains(&"moveq\t#0x54,%d1".into()) && mask.contains(&"muls.w\t%d0,%d1".into()), "{mask:?}");
    // Refused: a longword product of an unsigned word (the `.l` indices
    // are all `muls.w`).
    assert!(
        error("function t: integer32;\nbegin\n  t := pk * 44;\nend;\n")
            .contains("a longword product of a `0..65535` variable")
    );
}

/// An element of another unit's array (codegen-patterns 5.2, "Another
/// unit's array"): `movea.l #sym,An`, the lower bound in the displacement,
/// the base after the index's value and before its scaling (module-local
/// 0xE4649C `move.w (8,A6),D0; movea.l #PROC1_$TYPE,A0; move.w D0,D1;
/// add.w D1,D1; cmpi.w #2,(-2,A0,D1.w)`); after a scaling with `neg`,
/// moved above its last `add` by the scheduler (0xE1AA5A).
#[test]
fn other_units_array_elements() {
    assert_eq!(
        body("function t: integer32; internal;\nbegin\n  t := xs[wi];\nend;\n"),
        [
            "move.w\t(WI).l,%d0",
            "movea.l\t#XS,%a0",
            "add.w\t%d0,%d0",
            "move.w\t(-2,%a0,%d0.w),%d0",
            "ext.l\t%d0",
        ]
    );
    // ×12 (TTY_$I_WAIT 0xE1C24A for ×4, 0xE1C22E for ×12).
    assert_eq!(
        body("function t: integer32; internal;\nbegin\n  t := xrs[wi].a;\nend;\n"),
        [
            "move.w\t(WI).l,%d0",
            "movea.l\t#XRS,%a0",
            "lsl.w\t#2,%d0",
            "move.w\t%d0,%d1",
            "add.w\t%d1,%d1",
            "add.w\t%d1,%d0",
            "move.l\t(-0xc,%a0,%d0.w),%d0",
        ]
    );
    // ×56: the base generated after the scaling (0xE1AA50..0xE1AA62).
    assert_eq!(
        body("function t: integer32; internal;\nbegin\n  t := xbs[wi].a;\nend;\n"),
        [
            "move.w\t(WI).l,%d0",
            "lsl.w\t#3,%d0",
            "move.w\t%d0,%d1",
            "neg.w\t%d0",
            "lsl.w\t#3,%d1",
            "movea.l\t#XBS,%a0",
            "add.w\t%d1,%d0",
            "move.l\t(-0x38,%a0,%d0.w),%d0",
        ]
    );
    // Refused: in a loop (loaded in the loop or held from before it,
    // TTY_$K_DRAIN_OUTPUT 0xE67AF0).
    let e = error("procedure t; internal;\nbegin\n  while w > 0 do l := xs[wi];\nend;\n");
    assert!(e.contains("another unit's array in a loop"), "{e}");
    // A displacement beyond a byte: `lea (0,An,Dx),Am`, then `(d,Am)`; the
    // base in A0 and A1 free and never written, the address in A1
    // (NETBUF_$RTN_DAT 0xE0F07A..0xE0F086 `movea.l #MMAP,A0; lsl.l #4,D3;
    // lea (0,A0,D3.l),A1; move.w (806,A5),(-8186,A1)`; bead
    // domain-pascal-1ibr, [`element_addresses_as_values`]).
    assert_eq!(
        body("procedure t; internal;\nbegin\n  l := xh[wi];\nend;\n"),
        [
            "move.w\t(WI).l,%d0",
            "movea.l\t#XH,%a0",
            "add.w\t%d0,%d0",
            "lea\t(0,%a0,%d0.w),%a1",
            "move.w\t(-0xc8,%a1),%d0",
            "ext.l\t%d0",
            "move.l\t%d0,(L).l",
        ]
    );
    // The same array in a later statement with no call between: the
    // base's register read again (module-local 0xE5B704 at 0xE5B756
    // `clr.l (0,A1,D3.w)` after `clr.l (0,A1,D2.w)`; bead
    // domain-pascal-lnzy, `tools/basesurvey.py pairs`), also after an
    // `if` its load dominates (KBD_$GET_DESC 0xE1AA74).
    assert_eq!(
        body("procedure t; internal;\nbegin\n  l := xs[wi];\n  l := xs[wi2];\nend;\n"),
        [
            "move.w\t(WI).l,%d0",
            "movea.l\t#XS,%a0",
            "add.w\t%d0,%d0",
            "move.w\t(-2,%a0,%d0.w),%d0",
            "ext.l\t%d0",
            "move.l\t%d0,(L).l",
            "move.w\t(WI2).l,%d0",
            "add.w\t%d0,%d0",
            "move.w\t(-2,%a0,%d0.w),%d0",
            "ext.l\t%d0",
            "move.l\t%d0,(L).l",
        ]
    );
    let held =
        body("procedure t; internal;\nbegin\n  if xs[wi] = 0 then l := 0;\n  l := xs[wi2];\nend;\n");
    assert_eq!(
        held.iter()
            .filter(|i| i.starts_with("movea.l\t#XS,"))
            .count(),
        1,
        "{held:?}"
    );
    // Refused: the earlier load not dominating (in a `then` part); the
    // earlier element through `lea (0,An,Dx),Am` (49 reloads against 75
    // bases kept); a `lea` from the kept base (8 sites, not settled).
    let e =
        error("procedure t; internal;\nbegin\n  if w = 0 then l := xs[wi];\n  l := xs[wi2];\nend;\n");
    assert!(e.contains("does not dominate"), "{e}");
    let e = error("procedure t; internal;\nbegin\n  l := xh[wi];\n  l := xh[wi2];\nend;\n");
    assert!(e.contains("after the earlier element's `lea"), "{e}");
    let e = error("procedure t; internal;\nbegin\n  l := xs[wi];\n  pp := addr(xs[wi2]);\nend;\n");
    assert!(e.contains("from the kept base"), "{e}");
    // Refused: the later element a call's argument, pushed or by address
    // (its last read a push: 12.4 R4(c) would give the base a
    // callee-saved register; a kept base for a later call's arguments is
    // A0 in the image, FILE_$LOCK_INIT 0xE327EE); past a loop; with an
    // address register given a value between (0xE12F5A, SIO2681_$INIT
    // 0xE33432).
    for routine in [
        "procedure t; internal;\nbegin\n  l := xs[wi];\n  g(xs[wi2], w);\nend;\n",
        "procedure t; internal;\nbegin\n  l := xs[wi];\n  g(w, xs[wi2]);\nend;\n",
    ] {
        let e = error(routine);
        assert!(e.contains("as an argument of a call"), "{routine}: {e}");
    }
    let e = error(
        "procedure t; internal;\nbegin\n  l := xs[wi];\n  while w > 0 do w := w - 1;\n  l := xs[wi2];\nend;\n",
    );
    assert!(e.contains("past a loop"), "{e}");
    let e = error(
        "procedure t; internal;\nbegin\n  l := xs[wi];\n  w := ip^[2];\n  l := xs[wi2];\nend;\n",
    );
    assert!(
        e.contains("an address register given a value between"),
        "{e}"
    );
    // Refused, review of bead domain-pascal-rlnm: an index read from the
    // same variable (SIO_$INIT 0xE32CA2); a store whose value needs an
    // address register (TERM_$CONTROL 0xE66B4C); the first argument pushed
    // after a pad (NAME_$FREE_ASID 0xE74DDE).
    let e = error("procedure t; internal;\nbegin\n  if xsr.a[xsr.n] = 0 then l := 0;\nend;\n");
    assert!(e.contains("read from the same variable"), "{e}");
    let e = error("procedure t; internal;\nbegin\n  xsr.n := xsr.a[wi];\nend;\n");
    assert!(e.contains("another part of the same variable"), "{e}");
    let e = error("procedure t; internal;\nbegin\n  xs[wi] := pb^.n;\nend;\n");
    assert!(e.contains("whose value needs a register set up"), "{e}");
    let e = error("procedure t; internal;\nbegin\n  g(w, xs[wi2]);\nend;\n");
    assert!(e.contains("a call with a pad"), "{e}");
    // A call between: the base loaded again (27 reloads after a call).
    assert_eq!(
        body("procedure t; internal;\nbegin\n  l := xs[wi];\n  w := f(w);\n  l := xs[wi2];\nend;\n")
            .iter()
            .filter(|i| i.starts_with("movea.l\t#XS,"))
            .count(),
        2
    );
}

/// The address of an element of another unit's array as a value
/// (codegen-patterns 5.2, "The element's address as a value"; bead
/// domain-pascal-o1kl): the index's value, the base, the scaling, then
/// `lea (d,An,Dx),Ar`, `Ar` the allocator's.  A `with` record read twice
/// takes the dying base's register (XPD_$FIND_INDEX 0xE5AF56..0xE5AF60
/// `movea.l #0xEA551C,A0; muls.w #228,D1; lea (0,A0,D1.l),A0`); one live
/// across a call a callee-saved register, the base another (MMAP_$AVAIL
/// 0xE0CC76..0xE0CC80 `movea.l #MMAP,A0; move.l D2,D0; lsl.l #4,D0; lea
/// (0,A0,D0.l),A2`; the pad of the call's arguments scheduled into the
/// address as at XPD_$SET_DEBUGGER 0xE5BC98..0xE5BCA4 `subq.l #2,SP; add.w
/// D2,D1; lea (0,A0,D1.w),A3; move.w #2,-(SP); jsr ML_$LOCK`).  Read once
/// and not across a call, by the next instruction, the base in A0 (bead
/// domain-pascal-1ibr; `tools/regalloc.py elemonce`): A1 where A1 is free
/// and clean on every path (56 of 57: the module-local 0xE1C204 at
/// 0xE1C242 `lea (0,A0,D0.w),A1; move.l A1,(-80,A6)`), A0 itself where A1
/// is live or dirty on every path (9 of 9: 0xE32CD6 `lea (78,A0,D3.l),A0;
/// move.l A0,(-8,A6)`, A1 holding a dead address); otherwise refused.
#[test]
fn element_addresses_as_values() {
    assert_eq!(
        body("procedure t; internal;\nbegin\n  with xrs[wi] do begin\n    a := l;\n    c := b;\n  end;\nend;\n"),
        [
            "move.w\t(WI).l,%d0",
            "movea.l\t#XRS,%a0",
            "lsl.w\t#2,%d0",
            "move.w\t%d0,%d1",
            "add.w\t%d1,%d1",
            "add.w\t%d1,%d0",
            "lea\t(0,%a0,%d0.w),%a0",
            "move.l\t(L).l,(-0xc,%a0)",
            "move.l\t(-8,%a0),(-4,%a0)",
        ]
    );
    assert_eq!(
        body("procedure t; internal;\nbegin\n  with xws[wi] do begin\n    g(w, a);\n    b := 0;\n  end;\nend;\n"),
        [
            "pea\t(%a2)",
            "move.w\t(WI).l,%d0",
            "movea.l\t#XWS,%a0",
            "lsl.w\t#2,%d0",
            "subq.l\t#2,%sp",
            "lea\t(0,%a0,%d0.w),%a2",
            "pea\t(-4,%a2)",
            "move.w\t(W).l,-(%sp)",
            "jsr\t(G).l",
            "clr.w\t(-2,%a2)",
            // Below the reserved slot and the `with` temporary's (bead
            // domain-pascal-s9g0): `link #-8`.
            "movea.l\t(-0xc,%fp),%a2",
        ]
    );
    // Read twice, the last read a call's argument: held through the call
    // in a callee-saved register (12.4 R4(c); MMAP_$FREE_LIST 0xE0CB46..
    // 0xE0CB62 `lea (0,A0,D0.l),A2; move.w (-8182,A2),D2; ...; pea
    // (-8192,A2); bsr.w`).
    assert_eq!(
        body("procedure t; internal;\nbegin\n  with xws[wi] do begin\n    w := b;\n    g(w, a);\n  end;\nend;\n"),
        [
            "pea\t(%a2)",
            "move.w\t(WI).l,%d0",
            "movea.l\t#XWS,%a0",
            "lsl.w\t#2,%d0",
            "lea\t(0,%a0,%d0.w),%a2",
            "move.w\t(-2,%a2),(W).l",
            "subq.l\t#2,%sp",
            "pea\t(-4,%a2)",
            "move.w\t(W).l,-(%sp)",
            "jsr\t(G).l",
            "movea.l\t(-0xc,%fp),%a2",
        ]
    );
    // Read once, A1 clean: an address stored (the module-local routine
    // at 0xE1C204 at 0xE1C242), a `with` record used once, an address
    // after a call (A1 last
    // written by the call: 0xE01244 `lea (0,A0,D5.l),A1; move.l A1,D6`).
    assert_eq!(
        body("procedure t; internal;\nbegin\n  pp := addr(xs[wi]);\nend;\n"),
        [
            "move.w\t(WI).l,%d0",
            "movea.l\t#XS,%a0",
            "add.w\t%d0,%d0",
            "lea\t(-2,%a0,%d0.w),%a1",
            "move.l\t%a1,(PP).l",
        ]
    );
    assert_eq!(
        body("procedure t; internal;\nbegin\n  with xrs[wi] do b := 0;\nend;\n")[6..],
        ["lea\t(0,%a0,%d0.w),%a1", "clr.l\t(-8,%a1)"]
    );
    // (`wi` read from D0, which its store left holding it: the register
    // model's store cache, `crate::cache`.)
    assert_eq!(
        body("procedure t; internal;\nbegin\n  wi := f(wi);\n  pp := addr(xrs[wi]);\nend;\n")[9..],
        ["lea\t(-0xc,%a0,%d0.w),%a1", "move.l\t%a1,(PP).l"]
    );
    // A1 dirty on every path (the first statement's address): A0 itself
    // (0xE32CD6, A1 holding a dead `lea`).
    let b =
        body("procedure t; internal;\nbegin\n  pp := addr(xs[wi]);\n  pp := addr(xrs[wi]);\nend;\n");
    assert_eq!(b[3..5], ["lea\t(-2,%a0,%d0.w),%a1", "move.l\t%a1,(PP).l"]);
    assert_eq!(b[11..], ["lea\t(-0xc,%a0,%d0.w),%a0", "move.l\t%a0,(PP).l"]);
    // Refused: A1 dirty on some paths only (6 sites into A1, 6 into A0);
    // the base in another register (A0 held for a `with`); the read not
    // the next instruction (a store through a parameter's pointer).
    let e = error("procedure t; internal;\nbegin\n  if w > 0 then pp := addr(xs[wi]);\n  pp := addr(xrs[wi]);\nend;\n");
    assert!(e.contains("on some paths only"), "{e}");
    let e = error("procedure t; internal;\nbegin\n  with pb^ do begin\n    l := xh[wi];\n    n := 0;\n  end;\nend;\n");
    assert!(e.contains("from a base other than A0"), "{e}");
    let e = error("procedure t(var c: integer); internal;\nbegin\n  c := xh[wi];\nend;\n");
    assert!(e.contains("other than by the next instruction"), "{e}");
    // A base in A0 loaded from absolute memory (no such site in A0; the
    // two of the image, 0xE4999E and 0xE49A6C, are in A1).
    let e = error("procedure t; internal;\nbegin\n  pp := addr(cp^[wi]);\nend;\n");
    assert!(e.contains("from a symbol, a parameter's slot"), "{e}");
    // Wider elements through a loaded pointer stay refused (bead
    // domain-pascal-nqg1).
    let e = error("procedure t; internal;\nbegin\n  pp := addr(ip^[wi]);\nend;\n");
    assert!(e.contains("more than 1 byte"), "{e}");
}

/// An element address read once (bead domain-pascal-1ibr): A1 used up by
/// `cmpm.l (A1)+,(A0)+` is clean, the address goes there (0xE5AFE2..
/// 0xE5AFF4 `cmpm.l (A1)+,(A0)+; bne.s; ...; movea.l #0xEA551C,A0; add.w
/// D0,D0; lea (0,A0,D0.w),A1`; 0xE5B0C2, 0xE60EE4); an element written
/// back by `bset`/`bclr` from a base in A0 is refused (the image's three
/// such sites in A0 are `addq`/`subq`: ACL_$UP 0xE47058, 0xE41F5A,
/// 0xE42044).
#[test]
fn element_addresses_read_once_after_cmpm() {
    let src = "module m;
type
  uid_t = record hi, lo: integer32; end;
  pr_t = packed record f1: boolean; f2: boolean; pad: 0..16383; end;
  big_t = record pad: array[1..300] of char; flags: pr_t; n: integer; s: set of 0..15; end;
var
  bigs: extern array[0..7] of big_t;
  u1, u2: extern uid_t;
  w: extern 0..7;
  l: extern integer32;
";
    let lines = compile(&format!(
        "{src}procedure t;\nbegin\n  if u1 = u2 then l := bigs[w].n;\nend;\n"
    ))
    .unwrap();
    let at = lines
        .iter()
        .position(|l| l.starts_with("lea\t(0,%a0,"))
        .unwrap_or_else(|| panic!("{lines:?}"));
    assert_eq!(lines[at], "lea\t(0,%a0,%d0.w),%a1", "{lines:?}");
    assert_eq!(lines[at + 1], "move.w\t(0x12e,%a1),%d0", "{lines:?}");
    let e = compile(&format!(
        "{src}procedure t;\nbegin\n  bigs[w].flags.f1 := true;\nend;\n"
    ))
    .unwrap_err()
    .join("\n");
    assert!(e.contains("other than `addq`/`subq`"), "{e}");
}

/// Elements through a pointer loaded from memory (codegen-patterns 5.2,
/// "Arrays through a pointer"): 1 byte, the index then the pointer
/// (KBD_$FETCH_KEY 0xE1CB8A); wider elements and an index read through
/// the same pointer refused.
#[test]
fn elements_through_loaded_pointers() {
    assert_eq!(
        body("function t: char; internal;\nbegin\n  t := cp^[w];\nend;\n"),
        [
            "move.w\t(W).l,%d0",
            "movea.l\t(CP).l,%a0",
            "move.b\t(-1,%a0,%d0.w),%d0",
        ]
    );
    let e = error("function t: integer; internal;\nbegin\n  t := ip^[w];\nend;\n");
    assert!(e.contains("more than 1 byte"), "{e}");
    let e = error("function t: char; internal;\nbegin\n  t := pb^.cs^[pb^.n];\nend;\n");
    assert!(e.contains("its index is read through too"), "{e}");
    // A store whose value needs an address register (0xE6AA1C, the
    // value's pointer first): refused (review of bead domain-pascal-rlnm).
    let e = error("procedure t; internal;\nbegin\n  cp^[w] := pb^.cs^[1];\nend;\n");
    assert!(e.contains("whose value needs a register set up"), "{e}");
}

/// Ref 4.3.1, p. 4-5: a word sum, difference or product used as a longword
/// (a word variable's negation is not: `neg.w; ext.l`, /lib/kslib 0xC052,
/// bead domain-pascal-y1pv3) is computed in 32 bits, the operands extended first
/// (0xE0863C..0xE08642 `ext.l D3; subq.l #2,D3; move.l D3,...`;
/// 0xE07442..0xE0744A `ext.l D6; lsl.l #2,D6; ...`), not computed in 16
/// bits and extended (which loses the carry: 30000 + 30000).
#[test]
fn word_arithmetic_widened_is_done_in_32_bits() {
    assert_eq!(
        body("procedure t; internal;\nbegin\n  l := w - 2;\nend;\n"),
        [
            "move.w\t(W).l,%d0",
            "ext.l\t%d0",
            "subq.l\t#2,%d0",
            "move.l\t%d0,(L).l",
        ]
    );
    assert_eq!(
        body("procedure t; internal;\nbegin\n  l := w * 12;\nend;\n"),
        [
            "move.w\t(W).l,%d0",
            "ext.l\t%d0",
            "lsl.l\t#2,%d0",
            "move.l\t%d0,%d1",
            "add.l\t%d1,%d1",
            "add.l\t%d1,%d0",
            "move.l\t%d0,(L).l",
        ]
    );
    assert_eq!(
        body("procedure t; internal;\nbegin\n  l := -w;\nend;\n"),
        [
            "move.w\t(W).l,%d0",
            "neg.w\t%d0",
            "ext.l\t%d0",
            "move.l\t%d0,(L).l",
        ]
    );
    // ... but of a product in 32 bits.
    let s = body("procedure t; internal;\nbegin\n  l := -(w * 2);\nend;\n");
    assert!(s.iter().any(|l| l == "neg.l\t%d0"), "{s:?}");
    // A word times a constant that is not done with shifts: `muls.w`, its
    // 32-bit product (PROC1_$LOADAV_CALLBACK 0xE14C14..0xE14C1C).
    assert_eq!(
        body("procedure t; internal;\nbegin\n  l := w * 564;\nend;\n"),
        [
            "move.w\t(W).l,%d0",
            "muls.w\t#0x234,%d0",
            "move.l\t%d0,(L).l",
        ]
    );
    // A 32-bit `lshft' (or `rshft' of an unsigned word) stored into a word
    // by 16 or more: narrowed to the word, where only zeros remain (no
    // site; bead domain-pascal-4rfc).
    for stmt in [
        "w := lshft(w, 16);",
        "w := lshft(w, 17);",
        "u := rshft(u, 16);",
    ] {
        let e = error(&format!("procedure t; internal;\nbegin\n  {stmt}\nend;\n"));
        assert!(e.contains("into a 16-bit target"), "{stmt}: {e}");
    }
    // ... while an `integer`'s `rshft` by 16 is done in 32 bits, its low
    // word stored (ref p. 4-171).
    assert_eq!(
        body("procedure t; internal;\nbegin\n  w := rshft(w, 16);\nend;\n"),
        [
            "move.w\t(W).l,%d0",
            "ext.l\t%d0",
            "clr.w\t%d0",
            "swap\t%d0",
            "move.w\t%d0,(W).l",
        ]
    );
    // A word `lshft' used as a longword: expanded by its sign and shifted
    // in 32 bits (owner's ruling, reference-clarifications "Lshft of a
    // 16-bit operand"; `ext.l; lsl.l` in compiled code).
    assert_eq!(
        body("procedure t; internal;\nbegin\n  l := lshft(w, 8);\nend;\n"),
        [
            "move.w\t(W).l,%d0",
            "ext.l\t%d0",
            "lsl.l\t#8,%d0",
            "move.l\t%d0,(L).l",
        ]
    );
    // `arshft' too (ref p. 4-29; /lib/gprlib gsr_vector 0x40236).
    assert_eq!(
        body("procedure t; internal;\nbegin\n  l := arshft(w, 3);\nend;\n"),
        [
            "move.w\t(W).l,%d0",
            "ext.l\t%d0",
            "asr.l\t#3,%d0",
            "move.l\t%d0,(L).l",
        ]
    );
}

/// `(d,An,Dn.w)' sign-extends the index register: a word index is only
/// used as a `.w` one when every index x size of its type or of the array's bounds fits
/// in 16 bits.  Otherwise a variable whose type's range does not fit
/// either is widened by its sign and used as a `.l` index
/// (codegen-patterns 5.2, "Word indices used as `.l`"; bead
/// domain-pascal-wkg): AREA_$DELETE 0xE07C4A..0xE07C5E `clr.l D1; ...;
/// move.w D0,D1; ...; lsl.l #4,D1` for a `pinteger` held in a register
/// (33 zero-extended `.l` indices of 1-byte elements, 0xE1708C); `ext.l` for an `integer`
/// (0xE0ADD4 `ext.l; add.l`); `muls.w #228` (0xE3EBBA) and `mulu.w #150`
/// (0xE54D7C).  The rest is refused.
#[test]
fn word_index_wider_than_16_bits() {
    let decls = "type big = array[0..40000] of char; wide = array[0..20000] of integer;
  r228 = record a: integer32; z: array[1..112] of integer; end;
  r200 = record a: integer32; z: array[1..98] of integer; end;
var bs: extern big; ws2: extern wide; xr: extern array[1..300] of r228;
  cr: extern array[char] of r200; xsm: extern array[1..8] of r228;
";
    let t = |stmt: &str| {
        let lines = compile(&format!(
            "{DECLS}{decls}procedure t; internal;\nvar t: integer; t32: integer32;\n\
             s: 0..100; n: 0..20000; c: char;\nbegin\n  {stmt}\nend;\n"
        ));
        lines.map(|ls| {
            let start = ls.iter().position(|l| l == "T:").unwrap() + 2;
            let end = start
                + ls[start..]
                    .iter()
                    .position(|l| l.starts_with("unlk"))
                    .unwrap();
            ls[start..end].to_vec()
        })
    };
    // Zero-extended: a word held in a register only, the base between
    // the `clr.l` and the copy (AREA_$DELETE 0xE07C4A..0xE07C52).
    let held = compile(&format!(
        "{DECLS}{decls}procedure t(p: pinteger); options(val_param);\nbegin\n  \
         if p <> 0 then bs[p] := 'a';\nend;\n"
    ))
    .unwrap();
    let start = held.iter().position(|l| l == "clr.l\t%d1").unwrap();
    assert_eq!(
        held[start..start + 4],
        [
            "clr.l\t%d1",
            "movea.l\t#BS,%a0",
            "move.w\t%d0,%d1",
            "move.b\t#0x61,(0,%a0,%d1.l)",
        ]
    );
    // A `.l` index widened by a transfer, into an array that fits: one
    // `muls.w`, as for the longword product `integer32(w) * 228` (codegen-
    // patterns 8, "Products of words used as longwords").
    assert_eq!(
        t("t32 := xsm[integer32(w)].a;").unwrap(),
        [
            "move.w\t(W).l,%d0",
            "movea.l\t#XSM,%a0",
            "muls.w\t#0xe4,%d0",
            "lea\t(0,%a0,%d0.l),%a1",
            "move.l\t(-0xe4,%a1),%d0",
        ]
    );
    assert_eq!(
        t("t := ws2[w];").unwrap(),
        [
            "move.w\t(W).l,%d0",
            "movea.l\t#WS2,%a0",
            "ext.l\t%d0",
            "add.l\t%d0,%d0",
            "move.w\t(0,%a0,%d0.l),%d0",
        ]
    );
    assert_eq!(
        t("t32 := xr[w].a;").unwrap(),
        [
            "move.w\t(W).l,%d0",
            "movea.l\t#XR,%a0",
            "muls.w\t#0xe4,%d0",
            "lea\t(0,%a0,%d0.l),%a1",
            "move.l\t(-0xe4,%a1),%d0",
        ]
    );
    assert_eq!(
        t("t32 := xr[u].a;").unwrap(),
        [
            "move.w\t(U).l,%d0",
            "movea.l\t#XR,%a0",
            "mulu.w\t#0xe4,%d0",
            "lea\t(0,%a0,%d0.l),%a1",
            "move.l\t(-0xe4,%a1),%d0",
        ]
    );
    // A non-negative `integer16` subrange as an unsigned word (Reported
    // by ../source: SR10.2 /lib/kslib mbx_$qnotify 0x8660 `mulu.w #204`
    // for `mbx_$chan_num_t = 0..255`).
    // `ws2[n]`, zero-extended, is refused below as for a `0..65535` one.
    let got = t("t32 := xr[n].a;").unwrap();
    assert!(got.contains(&"mulu.w\t#0xe4,%d0".to_string()), "{got:?}");
    // A `for` loop through it steps the pointer by the element size, as
    // for a narrower array.
    let got = t("for t := 1 to 8 do xr[t].a := 0;").unwrap();
    assert!(got.contains(&"lea\t(0xe4,%a0),%a0".to_string()), "{got:?}");
    for (stmt, msg) in [
        ("t := ws2[n];", "a zero-extended `.l` index of another unit's array read from memory"),
        ("ws2[w + 1] := 1;", "a computed word index"),
        (
            "bs[u] := 'a';",
            "a zero-extended `.l` index of another unit's array read from memory",
        ),
    ] {
        let e = t(stmt).unwrap_err();
        assert!(e[0].contains(msg), "{stmt}: {e:?}");
    }
    // An unsigned byte, widened to a word first (/sys/dm/dm 0x19EBE `clr.w
    // D1; move.b (213,A5),D1; mulu.w #1312,D1`; bead domain-pascal-b6dxo).
    let got = t("t32 := cr[c].a;").unwrap();
    assert!(got.iter().any(|l| l.starts_with("clr.w")), "{got:?}");
    assert!(got.iter().any(|l| l.starts_with("mulu.w\t#0xc8,")), "{got:?}");
    // A type whose range times the size fits keeps the word.
    let out = t("bs[s] := 'a';").unwrap();
    assert!(out.iter().any(|l| l.ends_with("%d0.w)")), "{out:?}");
}

/// `btst #k,Dn' takes k mod 32: an element beyond the set's bits is refused.
#[test]
fn set_element_outside_the_set_is_refused() {
    let e = error("function t: boolean; internal;\nbegin\n  t := 20 in ss;\nend;\n");
    assert!(e.contains("constant element outside the set's bits"), "{e}");
}

/// codegen-patterns 8: products of words used as longwords are one
/// `muls.w`/`mulu.w` (bead domain-pascal-1x1): PROC1_$LOADAV_CALLBACK
/// 0xE14C14 `muls.w #5240`; 0xE10A7E `move.w D2,D4; muls.w (-866,A2),D4`;
/// SIO_$K_TIMED_BREAK 0xE67F28 `mulu.w #250` of a `0..65535` word.
#[test]
fn word_products_used_as_longwords() {
    let f = |e: &str| {
        body(&format!(
            "function t: integer32; internal;\nbegin\n  t := {e};\nend;\n"
        ))
    };
    assert_eq!(f("w * 5240"), ["move.w\t(W).l,%d0", "muls.w\t#0x1478,%d0"]);
    assert_eq!(f("w * w"), ["move.w\t(W).l,%d0", "muls.w\t(W).l,%d0"]);
    assert_eq!(f("u * 250"), ["move.w\t(U).l,%d0", "mulu.w\t#0xfa,%d0"]);
    // A constant done with shifts: extended first (0xE07442, x12).
    assert_eq!(f("w * 12")[..2], ["move.w\t(W).l,%d0", "ext.l\t%d0"]);
    // A word times a word for a word: `mul<s>.w` (0xE30A9A).
    assert_eq!(
        body("function t: integer; internal;\nbegin\n  t := w * w;\nend;\n"),
        ["move.w\t(W).l,%d0", "muls.w\t(W).l,%d0"]
    );
}

/// codegen-patterns 8: M$ARITH calls (bead domain-pascal-5aw.5).  The pad
/// before a word argument, argument 2 pushed first, `addq.w #8,SP` unless
/// the procedure-call rule skips it, the result in D0.
#[test]
fn marith_calls() {
    let f = |e: &str| {
        body(&format!(
            "function t: integer32; internal;\nbegin\n  t := {e};\nend;\n"
        ))
    };
    // M$MIS$LLL, a constant beyond a word as argument 2 (0xE14BFA); the
    // last call of the routine is not popped (0xE16AD8).
    assert_eq!(
        f("l * 60296"),
        [
            "move.l\t#0xeb88,-(%sp)",
            "move.l\t(L).l,-(%sp)",
            "jsr\t(M$MIS$LLL).l",
        ]
    );
    // M$MIS$LLW: the word is argument 2 whichever side it is on.
    for e in ["l * w", "w * l"] {
        assert_eq!(
            f(e),
            [
                "subq.l\t#2,%sp",
                "move.w\t(W).l,-(%sp)",
                "move.l\t(L).l,-(%sp)",
                "jsr\t(M$MIS$LLW).l",
            ],
            "{e}"
        );
    }
    assert_eq!(f("l * 564")[3], "jsr\t(M$MIS$LLW).l");
    assert_eq!(f("l div 12")[3], "jsr\t(M$DIS$LLW).l");
    assert_eq!(f("l div l")[2], "jsr\t(M$DIS$LLL).l");
    assert_eq!(f("l mod l")[2], "jsr\t(M$OIS$LLL).l");
    // An M$ARITH result as argument 1 of another: the inner call popped,
    // then the outer pad (0xE1695C..0xE16970).
    assert_eq!(
        f("(l div w) * w"),
        [
            "subq.l\t#2,%sp",
            "move.w\t(W).l,-(%sp)",
            "move.l\t(L).l,-(%sp)",
            "jsr\t(M$DIS$LLW).l",
            "addq.w\t#8,%sp",
            "subq.l\t#2,%sp",
            "move.w\t(W).l,-(%sp)",
            "move.l\t%d0,-(%sp)",
            "jsr\t(M$MIS$LLW).l",
        ]
    );
    // The same operand twice: copied on the stack (OS_$SHUTDOWN
    // 0xE6D604); the result modified in place in D0 (0xE39C3E `add.l
    // (14,A6),D0`).
    assert_eq!(
        f("l * l + l"),
        [
            "move.l\t(L).l,-(%sp)",
            "move.l\t(%sp),-(%sp)",
            "jsr\t(M$MIS$LLL).l",
            "add.l\t(L).l,%d0",
        ]
    );
    // Popped when a statement with pushes follows.
    let b = body("procedure t; internal;\nbegin\n  l := l div l;\n  l := l * l;\nend;\n");
    assert_eq!(b[3], "addq.w\t#8,%sp");
    assert_eq!(b.last().unwrap(), "move.l\t%d0,(L).l");
}

/// codegen-patterns 12.4 R3: an M$ARITH call writes only D0 and A0, so a
/// value lives in D1 across it (31 of 83 calls in the survey; 0xE3CB8E
/// A1).
#[test]
fn values_live_in_d1_across_marith() {
    let b =
        body("procedure t(y: integer); internal;\nbegin\n  l := l div 1000;\n  w := y;\nend;\n");
    assert_eq!(
        b,
        [
            "move.w\t(8,%fp),%d1",
            "subq.l\t#2,%sp",
            "move.w\t#0x3e8,-(%sp)",
            "move.l\t(L).l,-(%sp)",
            "jsr\t(M$DIS$LLW).l",
            "move.l\t%d0,(L).l",
            "move.w\t%d1,(W).l",
        ]
    );
}

/// codegen-patterns 12.4 R4(c): a value defined before an M$ARITH call's
/// operands and last read by its argument push is held through the call,
/// out of D0 (SAU4 TIME_$GET_ADJUST 0xF817472 `current_delta` in D1;
/// Uncertain, one site): `x` takes D1, so `y`, live across the call, D2.
#[test]
fn values_held_through_marith() {
    let b = body(
        "procedure t(x: integer32; y: integer); internal;\nbegin\n  l := x div 1000;\n  w := y;\nend;\n",
    );
    assert_eq!(
        b,
        [
            "move.l\t%d2,-(%sp)",
            "move.l\t(8,%fp),%d1",
            "subq.l\t#2,%sp",
            "move.w\t(0xc,%fp),%d2",
            "move.w\t#0x3e8,-(%sp)",
            "move.l\t%d1,-(%sp)",
            "jsr\t(M$DIS$LLW).l",
            "move.l\t%d0,(L).l",
            "move.w\t%d2,(W).l",
            "move.l\t(-8,%fp),%d2",
        ]
    );
}

/// codegen-patterns 8: division and mod forms.
#[test]
fn division_forms() {
    let fw = |e: &str| {
        body(&format!(
            "function t: integer; internal;\nbegin\n  t := {e};\nend;\n"
        ))
    };
    let sw = |e: &str| {
        body(&format!(
            "procedure t; internal;\nbegin\n  w := {e};\nend;\n"
        ))
    };
    let fl = |e: &str| {
        body(&format!(
            "function t: integer32; internal;\nbegin\n  t := {e};\nend;\n"
        ))
    };
    // integer16 by a variable (TPAD_$INIT 0xE335F4).
    assert_eq!(
        fw("w div w"),
        ["move.w\t(W).l,%d0", "ext.l\t%d0", "divs.w\t(W).l,%d0"]
    );
    // Signed by a power of two: bias and `asr` (CAL_$WEEKDAY 0xE68698;
    // PROC1_$LOADAV_CALLBACK 0xE14BEE).
    assert_eq!(
        fw("w div 4"),
        [
            "move.w\t(W).l,%d0",
            "bpl.s\t1f",
            "addq.w\t#3,%d0",
            "1:",
            "asr.w\t#2,%d0"
        ]
    );
    assert_eq!(
        fl("l div 1024"),
        [
            "move.l\t(L).l,%d0",
            "bpl.s\t1f",
            "addi.l\t#0x3ff,%d0",
            "1:",
            "asr.l\t#8,%d0",
            "asr.l\t#2,%d0"
        ]
    );
    // Unsigned by a power of two: `lsr.w` (LOG_$READ's worker 0xE177D8;
    // no `divu.w #2^k` in compiled code), the word result zero-extended
    // as below.
    assert_eq!(
        fl("u div 4"),
        [
            "move.w\t(U).l,%d0",
            "clr.l\t%d1",
            "lsr.w\t#2,%d0",
            "move.w\t%d0,%d1",
            "move.l\t%d1,%d0",
        ]
    );
    // `mod` by a power of two is a division (CAL_$DECODE_TIME 0xE68800).
    assert_eq!(fw("w mod 4")[2], "divs.w\t#4,%d0");
    // Unsigned words: zero-extended, `divu.w` (0xE4CE1A..0xE4CE22); used as
    // a longword, the word result zero-extended into a new register
    // (0xE382CC), whose `clr.l` the scheduler moves into the stall after
    // the load (0xE382BE `clr.l D2` before the `divu.w`; codegen-patterns
    // 12.4 R11).
    assert_eq!(
        fl("u mod 101"),
        [
            "clr.l\t%d0",
            "move.w\t(U).l,%d0",
            "clr.l\t%d1",
            "divu.w\t#0x65,%d0",
            "swap\t%d0",
            "move.w\t%d0,%d1",
            "move.l\t%d1,%d0",
        ]
    );
    // A longword quotient used as a word: `divs.w` in place (0xE10CAE).
    assert_eq!(
        sw("l div 250"),
        [
            "move.l\t(L).l,%d0",
            "divs.w\t#0xfa,%d0",
            "move.w\t%d0,(W).l"
        ]
    );
    // A longword remainder by a word: `M$OIS$WLW`, a word result (0xE30D3E).
    assert_eq!(
        sw("l mod 32"),
        [
            "subq.l\t#2,%sp",
            "move.w\t#0x20,-(%sp)",
            "move.l\t(L).l,-(%sp)",
            "jsr\t(M$OIS$WLW).l",
            "move.w\t%d0,(W).l",
        ]
    );
    // A word difference divided in 32 bits (RIP_$SERVER 0xE68AE2).
    assert_eq!(
        fw("(w - 2) div 6"),
        [
            "move.w\t(W).l,%d0",
            "ext.l\t%d0",
            "subq.l\t#2,%d0",
            "divs.w\t#6,%d0"
        ]
    );
    // A word product divided (TPAD_$DATA 0xE69392..0xE6939A).
    assert_eq!(
        fw("(w * w) div 2200"),
        [
            "move.w\t(W).l,%d0",
            "muls.w\t(W).l,%d0",
            "divs.w\t#0x898,%d0"
        ]
    );
}

/// A word `div`/`mod` narrowed to a byte (`chr`) is the word operation,
/// its low byte used; a longword one goes through the narrowing of
/// codegen-patterns 8 (`div<s>.w` in place, `M$OI*$WLW`).
#[test]
fn word_div_mod_narrowed_to_a_byte() {
    assert_eq!(
        body("function t: char; internal;\nbegin\n  t := chr(w mod 10);\nend;\n"),
        [
            "move.w\t(W).l,%d0",
            "ext.l\t%d0",
            "divs.w\t#0xa,%d0",
            "swap\t%d0",
        ]
    );
    // A longword's remainder as its low word (VFMT_ 0xE6A8C4 `jsr
    // M$OIU$WLW`).
    assert_eq!(
        body("function t: char; internal;\nbegin\n  t := chr(l mod 10);\nend;\n").last().unwrap(),
        "jsr\t(M$OIS$WLW).l"
    );
    let e = error("function t: char; internal;\nbegin\n  t := chr(l div 10);\nend;\n");
    assert!(e.contains("a longword `div` used as a byte"), "{e}");
}

/// `x[i] := x[i] op c` (codegen-patterns 8, "Array elements"; bead
/// domain-pascal-9pkq): the settled shapes, and refusals of the others.
#[test]
fn element_updates() {
    let t = |stmt: &str| body(&format!("procedure t; internal;\nbegin\n  {stmt}\nend;\n"));
    // A word of the unit's data indexed by another unit's word, within a
    // byte: loaded, changed, stored (AUDIT_$CONTROL 0xE715CC..0xE715DA).
    assert_eq!(
        t("ws[wi] := ws[wi] + 1;"),
        [
            "move.w\t(WI).l,%d0",
            "add.w\t%d0,%d0",
            "move.w\t(-2,%a5,%d0.w),%d1",
            "addq.w\t#1,%d1",
            "move.w\t%d1,(-2,%a5,%d0.w)",
        ]
    );
    // Another unit's array: in place (PMAP_ 0xE13146..0xE13154).
    assert_eq!(
        t("xs[wi] := xs[wi] - 1;"),
        [
            "move.w\t(WI).l,%d0",
            "movea.l\t#XS,%a0",
            "add.w\t%d0,%d0",
            "subq.w\t#1,(-2,%a0,%d0.w)",
        ]
    );
    let refused = [
        // The unit's data, other indices or elements: both forms.
        (
            "ws[ws[1]] := ws[ws[1]] + 1;",
            "other than a word of a word array indexed by another unit's word variable",
        ),
        (
            "rs[wi].a := rs[wi].a + 1;",
            "other than a word of a word array indexed by another unit's word variable",
        ),
        // Through a pointer: both forms.
        ("ip^[wi] := ip^[wi] + 1;", "of the frame or through a pointer"),
        // Constants other than 1, operations other than `+`/`-`: not seen.
        (
            "ws[wi] := ws[wi] + 2;",
            "other than by adding or subtracting 1 ",
        ),
        (
            "xs[wi] := xs[wi] & 3;",
            "other than by adding or subtracting 1 ",
        ),
        // Another unit's array beyond a byte (bead domain-pascal-1ibr;
        // PCHIST_$COUNT 0xE1A1DC).
        (
            "xh[wi] := xh[wi] + 1;",
            "another unit's array at a displacement beyond a byte",
        ),
        // A volatile element: not seen.
        ("vs[wi] := vs[wi] + 1;", "volatile array"),
    ];
    for (stmt, want) in refused {
        let e = error(&format!("procedure t; internal;\nbegin\n  {stmt}\nend;\n"));
        assert!(e.contains(want), "{stmt}: {e}");
    }
}

/// domain-c's gap 35, a panic: another unit's array base held from an
/// earlier statement, then a second unit array indexed by an expression
/// with a call (`tab[f(i)^.opc]`): the call clears the held bases, and
/// the new base is recorded at the list's end (the insert at the length
/// counted before the index panicked).  The base is loaded after the call.
#[test]
fn other_unit_index_with_a_call_after_a_held_base() {
    let lines = compile(
        "module m;
type r_t = record opc: integer; end;
  rp = ^r_t;
  attr_t = record class: integer; x: integer; end;
var tab, tab2: extern array [0..99] of attr_t;
  n, y: integer;
function f(k: integer): rp; options(val_param); extern;
procedure p(i: integer); options(val_param);
begin
  y := tab2[i].x;
  if tab[f(i)^.opc].class = 3 then n := 1;
end;
",
    )
    .unwrap();
    let call = lines.iter().position(|l| l == "jsr\t(F).l").unwrap();
    let base = lines.iter().position(|l| l == "movea.l\t#TAB,%a0").unwrap();
    assert!(call < base, "{lines:?}");
}

/// Gprlib's gap 117 (codegen-patterns 8, "`&`"; bead
/// domain-pascal-0k7h): a longword in memory ANDed with a constant of 16
/// bits `moveq` cannot load is loaded first (/lib/gprlib 0x5F33A); a
/// negative one masks the low word (0xE06B56), but -32768 the longword
/// (0xE445EA); a wider constant and one for `moveq` still go first.
#[test]
fn long_and_constant_of_16_bits() {
    let and = |c: &str| {
        let lines = compile(&format!(
            "module m;
var l, r: extern integer32;
procedure p;
begin
  r := l & {c};
end;
"
        ))
        .unwrap();
        let k = lines.iter().position(|l| l.contains("and")).unwrap();
        lines[k - 1..=k].to_vec()
    };
    let load = "move.l\t(L).l,%d0";
    for (c, op) in [
        ("255", "andi.l\t#0xff,%d0"),
        ("16#FFFF", "andi.l\t#0xffff,%d0"),
        ("16#FFFFFC00", "andi.w\t#-0x400,%d0"),
        ("16#FFFF8001", "andi.w\t#-0x7fff,%d0"),
        ("16#FFFF8000", "andi.l\t#-0x8000,%d0"),
    ] {
        assert_eq!(and(c), [load, op], "{c}");
    }
    for (c, first) in [
        ("127", "moveq\t#0x7f,%d0"),
        ("16#FFFFFF80", "moveq\t#-0x80,%d0"),
        ("16#1FFFF", "move.l\t#0x1ffff,%d0"),
    ] {
        assert_eq!(and(c), [first, "and.l\t(L).l,%d0"], "{c}");
    }
}

/// A longword set held in a register loses a constant member in place
/// (SIO_$K_SET_PARAM 0xE68112 `andi.l #-33,D2`, 0xE68164 `andi.l
/// #-2049,D2`; codegen-patterns 5, "A held word set updated in place").
#[test]
fn held_set_loses_a_member_in_place() {
    let lines = compile(
        "module m;
type s32 = set of 0..31;
var n: extern integer;
procedure p(in mask: s32); options(val_param);
var c: s32;
begin
  c := mask;
  if 1 in c then
    if n = 1 then n := 2 else c := c - [5];
  if 2 in c then
    if n = 3 then n := 4 else c := c - [11];
  if 3 in c then n := 5;
end;
",
    )
    .unwrap();
    for op in ["andi.l\t#-0x21,%d", "andi.l\t#-0x801,%d"] {
        let k = lines.iter().position(|l| l.starts_with(op));
        let k = k.unwrap_or_else(|| panic!("{op}: {lines:?}"));
        let reg = &lines[k][lines[k].len() - 3..];
        assert!(!lines[k - 1].ends_with(&format!(",{reg}")), "{lines:?}");
        assert!(!lines[k + 1].starts_with("move.l\t%d"), "{lines:?}");
    }
}

/// A constant added to an object in memory (codegen-patterns 8, "Adding a
/// constant in memory"; beads domain-pascal-jpbl, domain-pascal-ws0h).
#[test]
fn constant_added_in_memory() {
    let body = |stmts: &str| {
        let lines = compile(&format!(
            "module m;
var a, b: extern integer32; v, w: extern integer; c: extern char;
procedure p;
begin
  {stmts}
end;
"
        ))
        .unwrap();
        let i = lines.iter().position(|l| l.starts_with("link")).unwrap();
        let j = lines.iter().position(|l| l.starts_with("unlk")).unwrap();
        lines[i + 1..j].to_vec()
    };
    // 0xE00A66; 0xE11576.
    assert_eq!(body("v := v + 16;"), ["moveq\t#0x10,%d0", "add.w\t%d0,(V).l"]);
    assert_eq!(body("a := a - 72;"), ["moveq\t#0x48,%d0", "sub.l\t%d0,(A).l"]);
    // `addq` and, alone, a wider constant (0xE03C2E).
    assert_eq!(body("v := v + 8;"), ["addq.w\t#8,(V).l"]);
    assert_eq!(body("a := a + 1024;"), ["addi.l\t#0x400,(A).l"]);
    // PACCT_$LOG 0xE5ACFE; gsr_blt 0x3B084.
    assert_eq!(
        body("a := a - 1024; b := b + 1024;"),
        ["move.l\t#0x400,%d0", "sub.l\t%d0,(A).l", "add.l\t%d0,(B).l"]
    );
    // A word's high byte (/lib/gprlib 0x53796, 0x5FD98); in a register for
    // two (0x3B084); a longword whole.  Gprlib gap 80, domain-pascal-0m6i.
    assert_eq!(body("v := v - 1024;"), ["subi.b\t#4,(V).l"]);
    assert_eq!(body("v := v + 16#8000;"), ["addi.b\t#-0x80,(V).l"]);
    assert_eq!(body("v := v + 1025;"), ["addi.w\t#0x401,(V).l"]);
    assert_eq!(
        body("v := v - 1024; w := w - 1024;"),
        ["move.w\t#0x400,%d0", "sub.w\t%d0,(V).l", "sub.w\t%d0,(W).l"]
    );
    // Another width: loaded again (0xE59610).
    let two = body("v := v - 16; a := a + 16;");
    assert_eq!(two.iter().filter(|l| l.starts_with("moveq")).count(), 2, "{two:?}");
    // Not kept over a call or another statement.
    let call = body("a := a + 1024; v := w; b := b + 1024;");
    assert_eq!(call.iter().filter(|l| l.starts_with("addi.l")).count(), 2, "{call:?}");
}

/// One bit inverted in memory (codegen-patterns 8; gprlib gap 115, bead
/// domain-pascal-7di7): DIR_$MAP_PAGE 0xE4B37C, /lib/gprlib 0x21C58 and
/// 0x646DE.
#[test]
fn one_bit_inverted_in_memory() {
    let one = |stmt: &str| {
        let lines = compile(&format!(
            "module m;
type f_t = packed record a, b, c: boolean; d: 0..8191; end;
  r_t = record x: integer; l: integer32; f: f_t; end; p_t = ^r_t;
procedure p(q: p_t); options(val_param);
begin
  {stmt}
end;
"
        ))
        .unwrap();
        let i = lines.iter().position(|l| l.starts_with("movea.l")).unwrap();
        let j = lines.iter().position(|l| l.starts_with("unlk")).unwrap();
        lines[i + 1..j].to_vec()
    };
    assert_eq!(one("q^.x := xor(q^.x, 1);"), ["bchg\t#0,(1,%a0)"]);
    assert_eq!(one("q^.x := xor(q^.x, 16#100);"), ["bchg\t#0,(%a0)"]);
    assert_eq!(
        one("q^.l := xor(q^.l, 16#200000);"),
        ["eori.l\t#0x200000,(2,%a0)"]
    );
    assert_eq!(one("q^.f.c := not q^.f.c;"), ["bchg\t#5,(6,%a0)"]);
}

/// The same push twice (codegen-patterns 1.5; gprlib gaps 116 and 121,
/// beads domain-pascal-m3vl, domain-pascal-g1g5): copied from the stack
/// when the operand has an extension word, else made again; a volatile
/// object is read each time.
#[test]
fn the_same_push_twice() {
    let pushes = |call: &str| {
        let lines = compile(&format!(
            "module m;
type r_t = record x: integer; l: integer32; w: integer; end; p_t = ^r_t;
var g, g2: integer32; v: [volatile] integer32;
procedure f(in a: integer32; in b: integer32); extern;
procedure h(in a: integer32; in b: integer32); options(val_param); extern;
procedure k(in a: integer; in b: integer); options(val_param); extern;
procedure p(q: p_t); options(val_param);
begin
  q^.l := 7; q^.x := 3;
  {call};
end;
"
        ))
        .unwrap();
        let j = lines.iter().position(|l| l.starts_with("jsr")).unwrap();
        lines[j - 2..j].to_vec()
    };
    let copy = "move.l\t(%sp),-(%sp)";
    assert_eq!(pushes("f(q^.l, q^.l)"), ["pea\t(2,%a2)", copy]);
    assert_eq!(pushes("f(g2, g2)"), ["pea\t(4,%a5)", copy]);
    assert_eq!(pushes("f(g, g)"), ["pea\t(%a5)", "pea\t(%a5)"]);
    assert_eq!(pushes("h(g2, g2)"), ["move.l\t(4,%a5),-(%sp)", copy]);
    assert_eq!(
        pushes("k(q^.w, q^.w)"),
        ["move.w\t(6,%a2),-(%sp)", "move.w\t(%sp),-(%sp)"]
    );
    assert_eq!(pushes("h(4194303, 4194303)"), ["move.l\t#0x3fffff,-(%sp)", copy]);
    assert_eq!(pushes("h(v, v)"), ["move.l\t(8,%a5),-(%sp)"; 2]);
}

/// `for i := 0 to p^.n`: the bound's load tested by its own flags
/// (ROUTE_$READ_USER_STATS 0xE6A6C4; bead domain-pascal-v14u).
#[test]
fn for_to_a_bound_through_a_pointer() {
    let lines = compile(
        "module m;
type r_t = record x: integer; n: integer; end; p_t = ^r_t;
procedure h(i: integer); options(val_param); extern;
procedure p(q: p_t); options(val_param);
var i: integer;
begin
  for i := 0 to q^.n do h(i);
end;
",
    )
    .unwrap();
    let k = lines.iter().position(|l| l == "move.w\t(2,%a0),%d0").unwrap();
    assert_eq!(lines[k + 1..k + 3], ["bmi.s\t1f", "move.w\t%d0,%d2"]);
}
