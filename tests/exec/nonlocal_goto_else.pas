{ Execution test (bead domain-pascal-vl2vg): a non-local `goto' (ref
  "Goto", p. 4-97) as the last statement of an `if' arm with an `else',
  of a `case' arm, and as a routine's last statement.  The call of
  pas_$nlg2 does not return, so no pop and no `bra' to the join follow it
  (/sys/dm/dm cmd_toggle 0x9D4C); the other arms go on to the join.
  call: NLE_$RUN w:0
  call: NLE_$RUN w:1
  call: NLE_$RUN w:2
  call: NLE_$RUN w:3
  call: NLE_$RUN w:4
  warns: best effort (not byte-identical): a non-local `goto`
  expect:
    mark 90
    mark 90
    mark 10
    mark 20
    mark 30
    mark 90
    mark 10
    mark 21
    mark 90
    mark 11
    mark 20
    mark 30
    mark 40
    mark 11
    mark 22
    mark 30
    mark 40
}
module nle;
%include 'exec.ins.pas';

procedure nle_$run(k: integer); options(val_param);
label out;

  procedure arms(n: integer); options(val_param);
  begin
    if n = 0 then begin
      exec_$mark(90);
      goto out;
    end
    else exec_$mark(10 + n div 3);
    case n of
      1, 3: exec_$mark(20);
      2: begin
           exec_$mark(21);
           goto out;
         end;
      otherwise exec_$mark(22);
    end;
    exec_$mark(30);
  end;

  procedure last;
  begin
    goto out;
  end;

begin
  arms(k);
  if k < 3 then last;
  exec_$mark(40);
  return;
out:
  exec_$mark(90);
end;
