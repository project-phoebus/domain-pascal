{ Execution test (Reported by ../source): an index that names an element
  before the array, as Apollo's programs do at times (/lib/gprlib
  gdm_dn560_vector), with a constant part, a sum of a signed and an
  unsigned word, and a scale that is no power of two.

  call: INDEX_BEFORE_$RUN w:-3 w:2
  call: INDEX_BEFORE_$RUN w:4 w:2
  expect:
    27
    28
    26
    28
    29
    16
    29
    27
    100
    41
    42
    40
    42
    43
    58
    50
    41
    100
}
module index_before;
%include 'exec.ins.pas';

type
  word = 0..65535;
  words = array [1..32765] of integer;
  three = array [1..10000] of record a, b, c: integer; end;
  all_t = array [1..64] of integer;

var
  all: all_t;

procedure index_before_$run(i: integer; u: word); options(val_param);
var
  k, j: integer;
  l: integer32;
  w: ^words;
  t: ^three;
begin
  for j := 1 to 64 do all[j] := j;
  w := addr(all[33]);
  t := addr(all[33]);
  k := i * 2;
  exec_$log_l(w^[k + 1]);
  exec_$log_l(w^[k + 2]);
  exec_$log_l(w^[k]);
  exec_$log_l(w^[k + u]);
  exec_$log_l(w^[u + k + 1]);
  exec_$log_l(t^[k + 1].b);
  exec_$log_l(t^[i + u].c);
  l := k;
  exec_$log_l(w^[l + 1]);
  w^[k + 1] := 100;
  exec_$log_l(all[33 + k]);
end;
