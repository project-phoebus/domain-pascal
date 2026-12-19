{ DISK_$UNASSIGN_ALL, 0xE6BE1C..0xE6BE4A (0x2E bytes; tools/imgdis.sh
  E6BE1C 2E), a fragment of the DISK_ module (code segment 0xE6B6DC,
  which aligns its loop heads up to DISK_$LV_MOUNT 0xE6CA3A:
  tools/loopalign.py switch DISK_).  Semantics:
  ../source/domain_os/disk/unassign_all.c (DISK_$UNASSIGN for volumes
  1..10, the status never looked at).

  Patterns (docs/codegen-patterns.md): 7.4 (a `for' loop with constant
  bounds and its index used in the body: the `dbf' count loaded first,
  `moveq #9,D2', then the index, `moveq #1,D3'; the index stepped with
  `addq.w #1' before `dbf'; the head 0xE6BE28 already 4-aligned, so no
  filler; the index's frame slot never written), 12.4 R3 (the count and
  the index live across the call: D2, D3, saved with `movem'), 1.1/1.6
  (two by-address arguments, popped with `addq.w #8,SP' inside the loop;
  `bsr.w' to DISK_$UNASSIGN, the routine before it in the module, outside
  this fragment: the manifest's `module-routines=' token, dpc
  --module-routine).

  Reconstructed (not known from the original): the names `status' and
  `i'; `vol' an `in' parameter of DISK_$UNASSIGN.  The index is passed by
  address, so it is stored to its frame word first (`move.w D3,(-6,A6)'
  at 0xE6BE28).  The frame, `link #-8': `status' at -4, `i' at -6 and the
  word of the loop's counter (section 2, "A loop's counter"), which
  stays in D2. }
module disk_;
type
  status_$t = integer32;

procedure disk_$unassign(in vol: integer; var status: status_$t); extern;

procedure disk_$unassign_all;
var
  status: status_$t;
  i: integer;
begin
  for i := 1 to 10 do
    disk_$unassign(i, status);
end;
