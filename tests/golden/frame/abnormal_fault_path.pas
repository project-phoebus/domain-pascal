{ Golden: codegen-patterns 9, `abnormal`: a local first set after the call
  is read on the handler's path too, where that path jumps past the set, so
  it stays in the frame.  /lib/kslib mbx_open's worker (SR10.2) reads its
  `no_rchan' and `rch' at its label, both in the frame: 0xDC64
  `st (-766,A6)', 0xDE84 `clr.w (-760,A6)'.  An object that the call's path
  always sets first, here through an `out' parameter, may be in a register;
  a result set only after the call stays in its slot (/lib/streams
  dfile1_$inq_byte_pos 0x1E232 `clr.l (-80,A6)', `move.l (-80,A6),D0').
  A pointer result the same: open_extended 0x3A482 `movea.l (-112,A6),A0'.
  (Bead domain-pascal-255s9.) }
module abnormal_fault_path;

function clean(out rec: integer32): integer32; options(abnormal, extern);
procedure work(out n: integer); extern;
procedure tell(in n: integer); options(val_param, extern);

procedure fault_path(in ch: integer);
label
  undo;
var
  rec: integer32;
  flag: boolean;
  n, m: integer;
begin
  if clean(rec) <> 0 then
    if ch <> 0 then goto undo;
  flag := true;
  n := 0;
  work(m);
  if m = 3 then begin
    flag := false;
    n := m;
    work(m);
  end;
  if m = 0 then return;
undo:
  if not flag and then (n <> 0) then tell(n);
end;

function late: integer32;
var
  rec: integer32;
begin
  if clean(rec) <> 0 then return;
  tell(1);
  late := 0;
  if rec = 2 then late := rec;
  tell(2);
end;

function opened: univ_ptr;
var
  rec: integer32;
begin
  opened := nil;
  if clean(rec) <> 0 then return;
  tell(1);
  opened := univ_ptr(rec);
  tell(2);
end;
