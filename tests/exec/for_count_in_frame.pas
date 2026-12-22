{ Execution test (codegen-patterns 7.4): a `for' over a held variable whose
  counter finds no data register free and stays in the frame, the variable
  used again after the loop (from /sys/sf/sf_helper's leading_str 0xC500, a
  second way to write it; refused before; bead domain-pascal-e4tac).

  call: FCF_$RUN -> l
  expect:
    => 1111
}
module for_count_in_frame;

type
  text_t = array[1..16] of char;

var
  a, b, d: text_t;

function lead(in s: univ text_t; n: integer; in q: univ text_t; m: integer;
              out x: integer): boolean;
label
  99;
var
  i: integer;
  c1, c2: char;
begin
  lead := false;
  if (n <= m) and then (n > 0) then begin
    for i := 1 to n do begin
      c1 := s[i];
      c2 := q[i];
      if c1 in ['A'..'Z'] then c1 := chr(ord(c1) + 32);
      if c2 in ['A'..'Z'] then c2 := chr(ord(c2) + 32);
      if c1 <> c2 then return;
    end;
    if (n >= m) or else (q[n + 1] = ':') then begin
      x := n + 1;
      lead := true;
    end;
  end;
99:
end;

function fcf_$run: integer32;
var
  r: integer32;
  x: integer;
begin
  a := 'AbCd            ';
  b := 'aBcD:x          ';
  d := 'abce:           ';
  r := 0;
  x := 0;
  if lead(a, 4, b, 6, x) and then (x = 5) then
    r := r + 1;
  x := 0;
  if (not lead(a, 4, d, 6, x)) and then (x = 0) then
    r := r + 10;
  if (not lead(a, 3, b, 6, x)) and then (x = 0) then
    r := r + 100;
  if lead(a, 4, b, 4, x) and then (x = 5) and then not lead(a, 0, b, 4, x) then
    r := r + 1000;
  fcf_$run := r;
end;
