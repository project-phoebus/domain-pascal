{ codegen-patterns 7.4, "Pointers stepped in `while' and `repeat' loops":
  NETBUF_$RTN_PKT 0xE0F0F4 `movea.l (16,A6),A0; lea (4,A0),A2; ...; move.l
  (-4,A2),-(SP); ...; addq.l #4,A2', the index gone; TTY_$I_PUT_CHARS
  0xE1B07A `move.b (A2)+,D5' for a byte read before the step, and
  DIR_$FIND_ENTRY 0xE4CAA8 `move.b (-1,A0,D0.w),D2' for one read after it;
  SMD_$FREE_HDM 0xE6DB3A, whose part that leaves the loop uses the index
  (bead domain-pascal-j8pw). }
module while_pointer_step;

type
  longs_t = array[1..8] of integer32;
  text_t = array[1..80] of char;

procedure free(x: integer32); options(extern, val_param);
procedure put(c: char); options(extern, val_param);

procedure rtn_pkt(in pages: longs_t; len: integer); options(val_param);
var i: integer;
begin
  i := 1;
  while len > 0 do begin
    free(pages[i]);
    len := len - 1024;
    i := i + 1;
  end;
end;

procedure put_chars(in buf: text_t; n: integer); options(val_param);
var k: integer; c: char;
begin
  k := 0;
  while k < n do begin
    c := buf[k + 1];
    k := k + 1;
    put(c);
  end;
end;

procedure after(in buf: text_t; n: integer); options(val_param);
var k: integer;
begin
  k := 0;
  repeat
    k := k + 1;
    put(buf[k]);
  until k = n;
end;

procedure leaves(var a: longs_t; x: integer32); options(val_param);
var i: integer;
begin
  i := 1;
  repeat
    if a[i] = x then begin
      a[i] := 0;
      exit;
    end;
    i := i + 1;
  until false;
end;
