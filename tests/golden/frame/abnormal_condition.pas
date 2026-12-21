{ Golden: codegen-patterns 9, `abnormal`: a call of one in a statement's own
  condition returns again there too, with the registers of its first
  return, so what is set before it and read after it stays in memory: the
  program's variables (SR10.2 /sys/dm/dm main 0x203DC `clr.l (2264,A5)',
  0x209AC `addq.w #1,(2348,A5)') and a routine's locals.  (Bead domain-pascal-lkmo4.) }
program abnormal_condition;
var
  st: integer32;
  faults: integer;
  shown: integer32;

function clean(out rec: integer32): integer32; options(abnormal, extern);
procedure work(in n: integer32); options(val_param, extern);
function open_it: integer32; extern;

procedure locals;
var rec, mine: integer32;
begin
  mine := 0;
  if clean(rec) <> 0 then begin
    if mine <> 0 then work(mine);
    return;
  end;
  mine := open_it;
  work(mine);
end;

begin
  faults := 0;
  shown := 0;
  if clean(st) <> 0 then begin
    faults := faults + 1;
    if faults > 100 then work(1);
    if shown <> 0 then work(2);
  end;
  shown := open_it;
  locals;
  work(3);
end.
