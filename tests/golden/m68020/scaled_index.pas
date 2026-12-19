{ codegen-patterns 14 ("Scaled index"); bead domain-pascal-vzzh.  With
  `-cpu mathchip' (MC68020 code, the SAU6..SAU9 kernels'), an array
  element's index is scaled by the operand's scale field instead of a
  shift or an add, and a displacement beyond a byte goes into the full
  extension word instead of `lea (0,An,Dx),Am; (d,Am)':

  - a longword element indexed by a word static: `move.w
    PROC1_$AS_ID,D1; move.l (0x3c,A5,D1.w*4),D0' (SAU9 FIM_$GET_FIM_ADDR
    0x3C40C390; the image's index register is D1, not the D0 dpc gives:
    open, bead domain-pascal-tbiu);
  - a word element indexed by a parameter's register, beyond a byte:
    `move.w (0xc42,A5,D2.w*2),(A0)' (SAU9 PROC1_$GET_TYPE 0x3C4175D4);
  - an 8-byte element copied out: `lea (0x3e0,A5,D0.w*8),A0; move.l
    (A0)+,(A1); move.l (A0)+,(4,A1)' (SAU9 NAME_$GET_NDIR_UID 0x3C45FD4E);
  - an element read and written through one index, in its register: a
    scale of 2 or 8 stays in both operands (SAU6 MMAP_$FREE_WSL
    0x7800D958 `move.w (0xa22,A5,D2.w*2),D3; clr.w (0xa22,A5,D2.w*2)';
    MBUS_$DEFINE_INT 0x7800B3B8 `move.l A0,(A5,D3.w*8); move.l
    (16,A6),(4,A5,D3.w*8)'), a scale of 4 is formed once and held (SAU9
    AREA_$FREE_ASID 0x3C4094BE `move.w D2,D3; lsl.w #2,D3');
  - no scale for the module's private variables, the array (SAU9
    AUDIT_$IS_PROCESS_AUDITED 0x3C4787B2 `move.w PROC1_$CURRENT,D0; add.w
    D0,D0; tst.w (-2,A5,D0.w)') or the index (MST_$GET_PRIVATE_SIZE
    0x3C44D0C8 `move.w (0xb76,A5),D0; ext.l D0; lsl.l #2,D0'); the four
    arrays above are exported (bead domain-pascal-9jvz);
  - a byte element beyond a byte, scale 1: `tst.b (0xd47,A5,D0.w)' (SAU9
    BAT_$ALLOCATE 0x3C442FD4). }
module scaled_index;

define fim_$user_fim_addr; name_$ndir_uid; proc1_$type; bat_$busy;
type
  idx_t = 0..63;
  uid_$t = record
    high: integer32;
    low: integer32;
  end;
var
  fim_pad: array[1..15] of integer32;                    { 0x00..0x3B }
  fim_$user_fim_addr: extern array[0..57] of integer32;         { 0x3C..0x123 }
  name_pad: array[1..175] of integer32;                  { 0x124..0x3DF }
  name_$ndir_uid: extern array[0..63] of uid_$t;                { 0x3E0..0x5DF }
  proc1_pad: array[1..817] of integer;                   { 0x5E0..0xC41 }
  proc1_$type: extern array[0..64] of integer;                  { 0xC42..0xCC3 }
  bat_pad: array[1..131] of integer;                     { 0xCC4..0xD46 }
  bat_$busy: extern array[0..31] of boolean;                    { 0xD47..0xD66 }
  audit_$suspend_count: array[0..63] of integer;
  cur: idx_t;
  proc1_$as_id: extern idx_t;
function fim_$get_fim_addr: integer32;
begin
  fim_$get_fim_addr := fim_$user_fim_addr[proc1_$as_id];
end;
procedure proc1_$get_type(pid: idx_t; out type_ret: integer); options(val_param);
begin
  type_ret := proc1_$type[pid];
end;
procedure name_$get_ndir_uid(out uid: uid_$t);
begin
  uid := name_$ndir_uid[proc1_$as_id];
end;
function bat_$is_busy(vol: integer): boolean; options(val_param);
begin
  bat_$is_busy := bat_$busy[vol];
end;
procedure reused(i: idx_t; out a, b: integer32; out c: integer); options(val_param);
begin
  c := proc1_$type[i];
  proc1_$type[i] := 0;
  a := name_$ndir_uid[i].high;
  name_$ndir_uid[i].high := 0;
  b := fim_$user_fim_addr[i];
  fim_$user_fim_addr[i] := 0;
end;
function suspended: boolean;
begin
  suspended := audit_$suspend_count[proc1_$as_id] = 0;
end;
function private_index: integer32;
begin
  private_index := fim_$user_fim_addr[cur];
end;
