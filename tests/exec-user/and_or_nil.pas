{ Execution test, native only (bead domain-pascal-0z7jx): a plain `and'/`or' whose
  right operand reads through the pointer the left one tests against nil
  (ref "And", p. 4-18, "Or", p. 4-134).  The aarch64 code leaves the read
  out when the pointer is nil, where a read of address 0 faults; the
  m68k's joins both, as Apollo's compiler does, and reads through nil.

  call: AND_OR_NIL_$RUN
  expect:
    0
    1
    0
    1
    1
    0
    1
    0
}
module and_or_nil;
%include 'exec.ins.pas';

type
  rec = record a, b: integer; end;
  ptr = ^rec;
  holder = record p: ptr; end;

var
  r: static rec;
  h: static holder;

procedure look(p: ptr); options(val_param);
var
  v: integer;
  b: boolean;
begin
  v := 0;
  if (p <> nil) and (p^.b = 3) then v := 1;
  exec_$log_w(v);
  v := 0;
  if (p = nil) or (p^.b = 4) then v := 1;
  exec_$log_w(v);
  h.p := p;
  b := (h.p <> nil) and (h.p^.a = 2) and (h.p^.b = 3);
  v := 0;
  if b then v := 1;
  exec_$log_w(v);
  v := 0;
  if not ((p <> nil) and (p^.b = 3)) then v := 1;
  exec_$log_w(v);
end;

procedure and_or_nil_$run;
begin
  r.a := 2;
  r.b := 3;
  look(nil);
  look(addr(r));
end;
