{ Golden: a longword of the frame tested against 0 and then stored or
  compared is loaded once (codegen-patterns 7.1, "A tested longword read
  again"; bead domain-pascal-vzjn).  NAME_$OLD_ADD_ENTRY 0xE56734 `move.l
  (-56,A6),D0; beq.s; move.l D0,(A3)`; 0xE0FECA `move.l (-292,A6),D1;
  beq.s; cmpi.l #0x50008,D1`; pushed, it is tested in memory: 0xE00B72. }
module tested_longword;

type
  status_t = record all: integer32; end;

procedure tl_$work(out status: status_t); extern;
procedure tl_$log(in status: status_t); extern;

procedure tl_$stored(in n: integer; out status_ret: status_t);
var
  status: status_t;
begin
  tl_$work(status);
  if status.all <> 0 then
    status_ret := status;
end;

procedure tl_$compared(out n: integer);
var
  status: status_t;
begin
  tl_$work(status);
  if (status.all = 0) or else (status.all = 16#50008) then
    n := 1;
end;

procedure tl_$passed;
var
  status: status_t;
begin
  tl_$work(status);
  if status.all <> 0 then
    tl_$log(status);
end;
