{ Execution test (owner 2026-12-11, bead domain-pascal-6t2v):
  a `text' file variable (ref 3.12, p. 3-48) opened, rewritten, written
  and closed ("Open" p. 4-130, "Rewrite" p. 4-168, "Close" p. 4-41,
  "Write, Writeln" pp. 4-215..4-220), in the forms SR10.2 /com/siotf,
  /com/siorf and /com/bind use: open(f, name, history, status), then
  rewrite(f); write and writeln to the variable, to a `var f: text'
  parameter and through a `^text' pointer; writeln(output, ...) and the
  standard output beside them; close(f).  The runner's stubs check
  open's and rewrite's arguments and print a line of an opened file
  after `[name] '.  Best effort, no kernel site.

  call: TEXTFILES_$RUN w:42
  expect:
    [-ERROUT] errout 42 -7|
    to output
    [-ERROUT] Zonker
    [-ERROUT] param Zon Zonker|
    [-ERROUT] pointer 7
    bare output
    [-ERROUT] closed
    0
}
module textfiles;
%include 'exec.ins.pas';

var
  errout: text;
  listing: ^text;
  st: integer32;
  name: array [1..10] of char;

procedure put(var f: text);
begin
  write(f, 'param ', name:3, ' ');
  writeln(f, name:-1, '|');
end;

procedure textfiles_$run(n: integer); options(val_param);
var
  l: integer32;
begin
  st := 5;
  open(errout, '-ERROUT', 'UNKNOWN', st);
  rewrite(errout);
  l := -7;
  writeln(errout, 'errout ', n:1, l:3, '|');
  writeln(output, 'to output');
  name := 'Zonker';
  writeln(errout, name:-1);
  put(errout);
  listing := addr(errout);
  writeln(listing^, 'pointer ', 7:1);
  writeln('bare output');
  writeln(output);
  close(errout);
  exec_$log_l(st);
end;
