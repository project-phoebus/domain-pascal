{ Golden: `with' over another unit's record (codegen-patterns 5.2,
  "`with`"; bead domain-pascal-mkub): the record's address in a
  temporary, held in an address register, with the temporary's 4-byte
  frame slot (PEB_$ASSOC 0xE5AD38 `link.w A6,#-4; movea.l
  #0xE24C78,A0'; PEB_$DISSOC 0xE5ADA4); without a `with', and for a
  constant element (RING_$SETUP_RX_DMA's `with dma[0]'), absolute
  operands. }
module with_extern;

type
  rec = record
    owner: integer;
    asid: integer;
    status: integer32;
  end;

var
  info: extern rec;
  chans: extern array [0..3] of rec;

procedure take(i: integer);
options(val_param);
begin
  with info do begin
    owner := i;
    asid := 3;
    status := 0;
  end;
end;

procedure plain(i: integer);
options(val_param);
begin
  info.owner := i;
  info.asid := 3;
end;

procedure chan(i: integer);
options(val_param);
begin
  with chans[0] do begin
    owner := i;
    asid := 3;
  end;
end;
