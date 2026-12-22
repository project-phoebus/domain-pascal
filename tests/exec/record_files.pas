{ Execution test (bead domain-pascal-ra1ie): a `file of' a record (ref
  3.12, p. 3-48): open with and without an error status ("Open", p.
  4-130), rewrite, write, reset ("Reset", p. 4-164), eof ("Eof", p.
  4-73), read, put, get and close, as SR10.2 /etc/audit/audit_daemon has
  them (0x8BFA..0x8C54, 0x962C..0x96C8): the file variable is the buffer,
  `write' a copy to it and pas_$put, `read' a copy from it and pas_$get.
  The runner's stubs check the sizes and keep the records.

  call: RECORD_FILES_$RUN w:3
  expect:
    1
    [cfg] closed
    0
    110
    220
    330
    [cfg] closed
    [cfg] closed
    77
}
module record_files;
%include 'exec.ins.pas';

type
  rec_t = record
    n: integer;
    v: integer32;
    s: array [1..9] of integer32;
  end;
  file_t = file of rec_t;

var
  g: file_t;

procedure step(var f: file_t);
begin
  put(f);
end;

function second(var f: file_t): integer32;
var
  r: rec_t;
begin
  second := -1;
  reset(f);
  if not eof(f) then get(f);
  if eof(f) then return;
  read(f, r);
  second := r.v;
end;

procedure record_files_$run(n: integer); options(val_param);
var
  f: file_t;
  r: rec_t;
  i: integer;
  st: integer32;
begin
  open(f, 'cfg', 'UNKNOWN');
  reset(f);
  if eof(f) then exec_$logv_w(1);
  rewrite(f);
  for i := 1 to n do begin
    r.n := i;
    r.v := i * 10;
    r.s[9] := 7;
    write(f, r);
  end;
  close(f);

  st := 5;
  open(f, 'cfg', 'UNKNOWN', st);
  exec_$logv_l(st);
  reset(f);
  while not eof(f) do begin
    read(f, r);
    if r.s[9] = 7 then exec_$logv_l(r.v + 100 * r.n);
  end;
  rewrite(f);
  r.v := 76;
  write(f, r, r);
  close(f);

  open(g, 'cfg', 'UNKNOWN', st);
  rewrite(g);
  write(g, r);
  r.v := 77;
  write(g, r);
  step(g);
  st := second(g);
  close(g);
  exec_$logv_l(st);
end;
