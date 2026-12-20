{ Execution test: signed fields of a packed record within one byte (bead
  domain-pascal-usjca): read into a word and a longword, compared and passed.

  call: SBF_$TOP w:-16 -> w
  call: SBF_$TOP w:15 -> w
  call: SBF_$LOW w:-8 -> l
  call: SBF_$LOW w:7 -> l
  call: SBF_$MID w:-2 -> l
  call: SBF_$MID w:1 -> l
  call: SBF_$LESS w:-3 -> l
  call: SBF_$LESS w:3 -> l
  dpc: --compiler-revision=8.89
  expect:
    => -16
    => 15
    => -8
    => 7
    => -2
    => 1
    => 1
    => 0
}
module signed_byte_field;
type
  r_t = packed record
    top: -16..15;
    rest: 0..7;
    hi: 0..15;
    low: -8..7;
    b1: 0..7;
    mid: -2..1;
    b2: 0..7;
  end;
var
  r: r_t;

function pass(n: integer): integer; options(val_param); internal;
begin
  pass := n;
end;

procedure fill; internal;
begin
  r.rest := 7;
  r.hi := 15;
  r.b1 := 7;
  r.b2 := 7;
end;

function sbf_$top(n: integer): integer; options(val_param);
begin
  fill;
  r.top := n;
  sbf_$top := pass(r.top);
end;

function sbf_$low(n: integer): integer32; options(val_param);
begin
  fill;
  r.low := n;
  sbf_$low := r.low;
end;

function sbf_$mid(n: integer): integer32; options(val_param);
begin
  fill;
  r.mid := n;
  sbf_$mid := r.mid;
end;

function sbf_$less(n: integer): integer32; options(val_param);
begin
  fill;
  r.top := n;
  if r.top < 0 then
    sbf_$less := 1
  else
    sbf_$less := 0;
end;
