{ Golden: codegen-patterns 7.1 "Rev 8.89 shares tails" (bead
  domain-pascal-t5fsp): arms of a `case' that end in the same call.  The
  ones whose pop is an `addq' share from the push on, `pea (A2); bra' kept
  in each because the pass rewrites the push (`pea (An)') when it comes to
  it; the ones whose pop is a `lea' share from their first equal push
  (print_opmod_use, cc.m68k 0x7F43A..0x7F6D6). }
module split_arms_rev889;
type
  buf_t = array [1..80] of char;
  buf_ptr_t = ^buf_t;

procedure print_rlen(p: buf_ptr_t; k: integer32); options(val_param); extern;
procedure prtint(p: buf_ptr_t; k: integer32; w: integer32); options(val_param); extern;
procedure start(p: buf_ptr_t); options(val_param); extern;

procedure show(p: buf_ptr_t; k: integer; a, b: integer32); options(val_param);
begin
  p^[1] := ' ';
  p^[k] := ' ';
  start(p);
  case k of
    0: print_rlen(p, a + 1);
    1: print_rlen(p, b + 2);
    2: prtint(p, a, 0);
    3: prtint(p, b, 0);
    4: prtint(p, a + b, 0);
    5: print_rlen(p, a - b);
  end;
  start(p);
end;
