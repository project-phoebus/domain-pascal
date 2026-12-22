{ Execution test (bead domain-pascal-99xwk): a string or a character
  assigned to a function's array result through the hidden address: the
  rest of the array is blanks (/sys/dm/dm line_num_to_asc 0x2E306), and
  single characters set after it; and a call's array result (/lib/ftnlib
  namelist's next_token, which calls itself).

  call: STR_$RUN
  dpc: --compiler-revision=8.7.127
  expect:
    mem 20 20 20 20 20 20 0a
    mem 61 62 63 20 20 20 20 20
    mem 7a 20 20 20 20
    mem 78 78 78 78 20 20 20 20
}
module string_result;
%include 'exec.ins.pas';
type
  seven_t = array[1..7] of char;
  eight_t = array[1..8] of char;
  five_t = array[1..5] of char;
define str_$run;

function blanks: seven_t;
begin
  blanks := ' ';
  blanks[7] := chr(10);
end;

function abc: eight_t;
begin
  abc := 'abc';
end;

function z: five_t;
begin
  z := 'z';
end;

{ calls itself, its result through a temporary }
function xs(in n: integer): eight_t;
begin
  if n = 0 then xs := 'x'
  else begin
    xs := xs(n - 1);
    xs[n + 1] := 'x';
  end;
end;

procedure str_$run;
var
  a: seven_t;
  b: eight_t;
  c: five_t;
begin
  a := blanks;
  exec_$log_mem(a, 7);
  b := abc;
  exec_$log_mem(b, 8);
  c := z;
  exec_$log_mem(c, 5);
  b := xs(3);
  exec_$log_mem(b, 8);
end;
