{ Execution test (bead domain-pascal-l8rpl; ref 5.5.6, p. 5-19): a call that
  comes back a second time as an argument of one with more arguments than
  registers: those on the stack are there again.  Native only: the m68k's
  code pushes the others first, and what is pushed is not kept.

  call: ABNORMAL_ARGS_$RUN
  expect:
    56
    55
    7
    6
}
module abnormal_args;

%include 'exec.ins.pas';

type
  frame_t = array[1..4] of integer32;

var
  f: frame_t;
  hits, total: integer32;

function fault_$catch(out rec: frame_t): integer32; options(abnormal); extern;
procedure fault_$throw(in rec: frame_t); extern;

{ Calls, and values held around them, that write over what was below the
  caller's frame. }
function deep(n: integer32): integer32; options(val_param);
var
  a: array[1..12] of integer32;
  i: integer;
begin
  for i := 1 to 12 do a[i] := n * i + 77;
  if n > 0 then
    deep := (a[1] + a[2]) * (a[3] + deep(n - 1)) + a[12]
  else
    deep := a[5];
end;

function eleven(a, b, c, d, e, g, h, i, j, k, l: integer32): integer32;
  options(val_param);
begin
  eleven := a + b + c + d + e + g + h + i + j + k + l;
end;

{ More arguments than registers: some are on the stack. }
procedure many(k: integer32); options(val_param);
var
  r: integer32;
begin
  hits := 0;
  r := eleven(1 - fault_$catch(f), k, k + 1, k + 2, k + 3, k + 4, k + 5, k + 6,
    k + 7, k + 8, k + 9);
  exec_$logv_l(r);
  total := total + deep(4);
  if hits = 0 then begin
    hits := 1;
    fault_$throw(f);
  end;
end;

function less(a: integer32; in b: integer32): integer32;
begin
  less := b - a;
end;

{ An expression passed by address: its temporary is not taken again. }
procedure temporary(k: integer32); options(val_param);
var
  r: integer32;
begin
  hits := 0;
  r := less(fault_$catch(f), k + 1);
  exec_$logv_l(r);
  total := total + less(k * 3, k * 50) + less(k * 4, k * 60);
  if hits = 0 then begin
    hits := 1;
    fault_$throw(f);
  end;
end;

procedure abnormal_args_$run;
begin
  total := 0;
  many(1);
  temporary(6);
end;
