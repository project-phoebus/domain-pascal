{ Execution test (codegen-patterns 7.4): a `with' over an element of one
  loop, then nested loops whose scaled indices are stepped in registers,
  as DIR_$OLD_FIND_UID_SLOT.  The register of a scaled index is not the
  `with' temporary's.

  call: WSI_$INIT
  call: WSI_$FIND w:3
  call: WSI_$FIND w:205
  call: WSI_$FIND w:402
  call: WSI_$FIND w:999
  expect:
    3
    205
    402
    -1
}
module with_scaled_index;
type
  slot_t = packed record
    key: integer;
    kind: 0..255;
    len: 0..255;
    rest: array[1..22] of integer;
  end;
  blk_t = packed record
    slots: array[1..3] of slot_t;
    kind: integer;
    tail: integer;
  end;
  dir_t = record
    n, used, per: integer;
    slots: array[1..5] of slot_t;
    blocks: array[1..400] of blk_t;
  end;
  dir_ptr_t = ^dir_t;
var
  d: dir_t;

procedure exec_$logv_l(v: integer32); options(val_param); extern;

procedure wsi_$init;
var
  i, k: integer;
begin
  d.n := 5;
  d.used := 4;
  d.per := 3;
  for i := 1 to 5 do begin
    d.slots[i].key := i;
    d.slots[i].kind := 1;
  end;
  for k := 1 to 4 do begin
    d.blocks[k].kind := 1;
    for i := 1 to 3 do begin
      d.blocks[k].slots[i].key := k * 100 + i + 1;
      d.blocks[k].slots[i].kind := 1;
    end;
  end;
  d.blocks[2].slots[3].key := 205;
end;

function find(dir: dir_ptr_t; want: integer; var len_out: integer): integer32;
options(val_param);
var
  i, j, k: 0..65535;
begin
  for i := 1 to dir^.n do
    with dir^.slots[i] do
      if (kind = 1) and then (key = want) then begin
        len_out := len;
        find := key;
        return;
      end;
  for k := 1 to dir^.used do
    if dir^.blocks[k].kind = 1 then
      for j := 1 to dir^.per do
        with dir^.blocks[k].slots[j] do
          if (kind = 1) and then (key = want) then begin
            len_out := len;
            find := key;
            return;
          end;
  find := -1;
end;

procedure wsi_$find(want: integer); options(val_param);
var
  len: integer;
begin
  exec_$logv_l(find(addr(d), want, len));
end;
