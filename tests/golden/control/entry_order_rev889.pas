{ Golden: register-model part C: which parameter gets the first register
  under Rev 8.89.  The last one in a procedure (cc.a88k 0x6B022: (16,A6) in
  A2, (8,A6) in A3); the first one in a function, whose result changes
  places with the last (0x23BBAE: (12,A6) in A3, (8,A6) in A2; 0x6B4E8:
  (10,A6) in D3, (8,A6) in D2). }
module entry_order_rev889;
type
  rec_p = ^rec_t;
  rec_t = record
    kind: integer;
    next: rec_p;
    size: integer;
  end;

procedure release(p: rec_p; n: integer); options(val_param); extern;
function alloc(n: integer): rec_p; options(val_param); extern;

procedure unlink(in out a: rec_t; in b: rec_t);
begin
  release(b.next, 1);
  a.next := b.next;
  a.kind := 0;
end;

function make(kind, size: integer): rec_p; options(val_param);
var
  r: rec_p;
begin
  r := alloc(size + 2);
  release(r, 2);
  r^.size := size * 2;
  r^.kind := kind;
  make := r;
end;
