{ Execution test: statics beyond 32K into the unit's data area, addressed
  absolutely from the block's address (Reported by ../source: SR10.2
  /com/ctnode's lists at A5+0x11348.., `pea 0x2F3D0' for an element).
  Best effort (the image's own bases for indexed access not reproduced).
  call: FAR_STATICS_$RUN @w:3 -> l
  call: FAR_STATICS_$COPY @w:2 -> l
  warns: best effort (not byte-identical): a static variable beyond 32K
  expect:
    => 1234567
    => 2000030
}
module far_statics;
%include 'exec.ins.pas';

type
  e = record a, b: integer32; c: array[1..36] of char end;

var
  big: array[1..40000] of char;
  x: integer;
  l: array[1..100] of e;

procedure set_b(var q: e; in v: integer32);
begin
  q.b := v;
end;

function far_statics_$run(in i: integer): integer32;
begin
  big[40000] := 'a';
  x := 7;
  l[i].a := 1000000;
  l[i + 1].a := 200000;
  set_b(l[i], 30000);
  l[i].c[36] := big[40000];
  if l[i].c[36] = 'a' then
    far_statics_$run := l[i].a + l[i + 1].a + l[i].b + 4567 - x * 0
  else
    far_statics_$run := -1;
end;

{ A block copy of an element beyond 32K (../source: /com/pst's 512-byte
  `tinfo := infos[prev, i]'). }
function far_statics_$copy(in i: integer): integer32;
var t: e;
begin
  l[i].a := 2000000;
  l[i].b := 30;
  t := l[i];
  far_statics_$copy := t.a + t.b;
end;
