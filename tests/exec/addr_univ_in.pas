{ Execution test: a pointer expression (`addr(x)') passed to an `in'
  formal of a larger `univ' type is stored into a frame temporary of a
  pointer's size, whose address is passed (Reported by ../source: SR10.2
  /lib/kslib mbx_util mwt 0x851E..0x8526 `lea (40,An),A1; move.l
  A1,(-n,A6); pea (-n,A6)' for ec2_$wait_slow_io's 8-byte list;
  mbx_misc start_helper 0xD5F2, pgm_$invoke_uid's 512-byte argv).  The
  callee reads the list's first entry, the pointer, and follows it.

  call: AUI_$RUN
  expect:
    40
    7
    41
}
module aui;
%include 'exec.ins.pas';

type
  list_t = array[1..2] of univ_ptr;
  argv_t = array[0..127] of univ_ptr;
  ec_t = record value: integer32; pad: integer32; end;
  ec_p = ^ec_t;
  box_t = record pad: array[1..20] of integer; ec: ec_t; end;
  box_p = ^box_t;

procedure wait(in l: univ list_t; in n: integer32);
var
  p: ec_p;
begin
  p := l[1];
  exec_$log_l(p^.value + n);
end;

procedure invoke(in argv: univ argv_t);
var
  p: ec_p;
begin
  p := argv[0];
  exec_$log_l(p^.value);
end;

procedure aui_$run;
var
  b: box_t;
  bp: box_p;
begin
  b.ec.value := 40;
  bp := addr(b);
  wait(addr(bp^.ec), 0);
  b.ec.value := 7;
  invoke(addr(b.ec));
  b.ec.value := 40;
  wait(addr(bp^.ec), 1);
end;
