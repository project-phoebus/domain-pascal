{ A word set loaded for a member of 8..15 serves the later members below 8
  while its register holds it (codegen-patterns 5.1; bead
  domain-pascal-5x3e4): TTY_$I_RCV 0xE1BBC2 `move.w (22,A2),D1; btst
  #9,D1; bne.w; btst #3,D1; beq.s; btst #4,D1'; in another block the
  member below 8 is the byte in memory, 0xE1BBEC `btst #0,(23,A2)'. }
module word_reused;

define rcv;

type
  flag_t = 0..15;
  flags_t = set of flag_t;
  rec_t = record
    a: array[1..11] of integer;
    flags: flags_t;
  end;

procedure put(n: integer); options(val_param); extern;

procedure rcv(var r: rec_t; n: integer); options(val_param);
begin
  if n = 13 then begin
    if not (9 in r.flags) then
      if 3 in r.flags then
        if not (4 in r.flags) then
          put(10);
  end
  else if 0 in r.flags then
    put(n);
end;
