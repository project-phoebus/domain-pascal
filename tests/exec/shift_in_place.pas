{ Execution test (/lib/gprlib gap 165, bead domain-pascal-1qhh;
  codegen-patterns 8): a word in memory doubled, or halved without a sign,
  in place: through a pointer, in the unit's data, an element, with signed
  and wrapping values; a signed halving rounds towards zero; a longword.

  call: SP_$RUN
  warns: best effort (not byte-identical)
  expect:
    2000
    -6
    -25536
    30000
    30000
    -1
    -3
    160
    140000
    4
}
module shift_in_place;
%include 'exec.ins.pas';
type
  rec_t = record a: integer; w: integer; u: 0..65535; l: integer32; end;
  rec_p = ^rec_t;
var
  r: rec_t;
  s: array[1..4] of integer;
  u: 0..65535;

procedure work(in out q: rec_t; in p: rec_p; in n: integer);
begin
  q.w := q.w * 2;
  exec_$log_l(q.w);
  p^.w := -3;
  q.w := lshft(p^.w, 1);
  exec_$log_l(q.w);
  p^.w := 20000;
  p^.w := lshft(p^.w, 1);
  exec_$log_l(p^.w);
  q.u := 60000;
  q.u := q.u div 2;
  exec_$log_l(q.u);
  u := 60001;
  u := rshft(u, 1);
  exec_$log_l(u);
  q.w := -1;
  q.w := rshft(q.w, 1);
  exec_$log_l(q.w);
  q.w := -7;
  q.w := q.w div 2;
  exec_$log_l(q.w);
  s[n] := 80;
  s[n] := s[n] * 2;
  exec_$log_l(s[n]);
  q.l := 70000;
  q.l := q.l * 2;
  exec_$log_l(q.l);
  q.a := 1;
  while q.a < 3 do q.a := q.a * 2;
  exec_$log_l(q.a);
end;

procedure sp_$run;
begin
  r.w := 1000;
  work(r, addr(r), 3);
end;
