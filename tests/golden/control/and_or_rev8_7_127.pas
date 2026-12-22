{ Golden: codegen-patterns 7.1, "Plain `and'/`or' under Rev 8.7.127"
  (bead domain-pascal-tpvnc), in a module without --program-forms: jumping
  code where the plain `and'/`or' is the whole condition (the last
  comparison of three first), a value under `not' (/sys/net/netman 0x938E,
  /lib/dblib xptb 0x150A4 with a call), of booleans alone (/lib/pmlib
  c_$map_to_apollo_cond 0x13380 `bsr; and.b (A0),D0; bpl') and as a member
  of an `and then' chain but its last (/lib/swtlib next_pn_component
  0x130C6); a call's result compared, `Scc; tst.b' (bead
  domain-pascal-9cri9); the labels of a `case' arm in written order
  (/lib/kslib mbx_$get_vec 0xCAF8). }
module and_or_rev8_7_127;
type
  char_ptr_t = ^char;
function my_pid: integer; extern;
function folding: boolean; extern;
procedure hit(n: integer); options(val_param); extern;

procedure whole_condition(a, b, c: integer); options(val_param);
begin
  if (a = 1) and (b = 2) and (c = 3) then hit(1);
  if (a = 4) or (b > 5) then hit(2);
end;

procedure under_not(a, b: integer); options(val_param);
begin
  if not ((a = 1) and (b = 2)) then hit(3);
  if not ((my_pid = 3) or (a = 0)) then hit(4);
end;

procedure booleans(var x, y: boolean);
begin
  if x and y then hit(5);
  if folding and y then hit(6);
end;

procedure members(c: char; var seen: boolean; n: integer); options(val_param);
begin
  if ((c >= '0') and seen) and then (c <= '9') then hit(7);
  if (n > 2) and then ((c = 'a') or (c = 'b')) then hit(8);
end;

procedure call_compared;
begin
  if my_pid = 1 then hit(9);
end;

procedure labels(n: integer); options(val_param);
begin
  case n of
    1, 2: hit(10);
    500: hit(11);
  end;
end;
