{ Execution test (bead domain-pascal-bs69m): a `case' on a boolean, compared
  as its byte, true as -1 (/lib/awslib translate 0x12236 `cmpi.b #-1; beq;
  tst.b; beq'), and a record with a volatile part passed by value (twait).
  call: CBO_$TRY w:0
  call: CBO_$TRY w:5
  expect:
    20
    0
    200
    7
    10
    1
    100
    12
}
module cbo;
%include 'exec.ins.pas';

type
  lock_t = record
    owner: integer32;
    lock_byte: [volatile] boolean;
  end;
  bits_t = packed record
    on: boolean;
    fill: 0..32767;
  end;

procedure cbo_$wait(lock: lock_t);
begin
  lock.owner := lock.owner + 7;
  if lock.lock_byte then exec_$logv_l(1) else exec_$logv_l(0);
end;

procedure cbo_$try(w: integer); options(val_param);
var
  b: boolean;
  l: lock_t;
  p: bits_t;
begin
  b := w <> 0;
  case b of
    true: exec_$logv_l(10);
    false: exec_$logv_l(20);
  end;
  l.owner := w;
  l.lock_byte := b;
  cbo_$wait(l);
  p.on := b;
  p.fill := 0;
  case p.on of
    true: exec_$logv_l(100);
    otherwise exec_$logv_l(200);
  end;
  l.owner := l.owner + 7;
  exec_$logv_l(l.owner);
end;
