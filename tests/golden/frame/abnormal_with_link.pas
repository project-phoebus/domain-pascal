{ Golden: codegen-patterns 9, `abnormal`: a `with's address and the static
  link live across the call are loaded from where the frame has them, not
  held (SR10.2 /lib/swtlib rloc_create 0x1A266 `move.l (A0),(-100,A6)',
  0x1A296 and 0x1A29E `movea.l (-100,A6),A1'; the kernel's
  DIR_$INSERT_ENTRY 0xE4FD58 `movea.l (-4,A6),A2'; cc.a88k REAL_TO_REAL
  0x4A772 `movea.l (A6),A0').  (Bead domain-pascal-5jq9h.) }
module abnormal_with_link;

type
  rec_t = record
    n: integer;
    m: integer;
    l: array[1..8] of integer32;
  end;

var
  recs: extern array[1..10] of rec_t;

function clean(out rec: integer32): integer32; options(abnormal, extern);
procedure tell(in n: integer); options(val_param, extern);

procedure in_with(k: integer); options(val_param);
var
  rec: integer32;
begin
  with recs[k] do begin
    n := 0;
    if clean(rec) <> 0 then begin
      tell(n);
      m := 1;
      return;
    end;
    tell(m);
  end;
end;

procedure outer(k: integer); options(val_param);
var
  got: integer;

  procedure inner;
  var
    rec: integer32;
  begin
    got := 1;
    if clean(rec) <> 0 then tell(got);
    got := 2;
  end;

begin
  got := k;
  inner;
  tell(got);
end;
