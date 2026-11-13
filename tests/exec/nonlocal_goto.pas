{ Execution test (bead domain-pascal-15kt; source-7e's /lib/dblib): a
  non-local `goto' (ref "Goto", p. 4-97) from a nested routine to its
  parent's label, and from a routine nested two levels in to its
  grandparent's: a call of the run time's pas_$nlg2 with the label and
  the frame (the stubs' reduced copy), the parent keeping its data base
  in its frame and reloading it at the label (reported, not the kernel:
  SR10.2 dblib's get_caller, `move.l A5,(-180,A6)`, `movea.l
  (-180,A6),A5` at 0x11274).  After the label the parent's locals, its
  value parameters and the unit's data read as they were before the
  call; the frames between are left (the nested routine's statements
  after the goto do not run).  Best effort.
  call: NLG_$RUN w:3 w:100
  call: NLG_$RUN w:0 w:100
  call: NLG_$DEEP w:7
  call: NLG_$DEEP w:-1
  warns: best effort (not byte-identical): a non-local `goto`
  expect:
    mark 1
    mark 2
    mark 3
    mark 102
    mark 42
    mark 1
    mark 2
    mark 3
    mark 4
    mark 100
    mark 104
    mark 42
    mark 7
    mark 77
    mark 42
    mark 99
    mark 99
    mark 42
}
module nlg;
%include 'exec.ins.pas';

var unit_w: integer := 42;

procedure nlg_$run(stop: integer; base: integer); options(val_param);
label done;
var count, i: integer;

  procedure step(k: integer); options(val_param);
  begin
    exec_$mark(k);
    if k = stop then goto done;
    count := count + 1;
  end;

  procedure walk;
  var j: integer;
  begin
    for j := 1 to 4 do step(j);
  end;

begin
  count := 0;
  i := base;
  walk;
  exec_$mark(i);
done:
  exec_$mark(i + count);
  exec_$mark(unit_w);
end;

procedure nlg_$deep(n: integer); options(val_param);
label out;
var keep: integer;

  procedure mid;

    procedure inner;
    begin
      if n >= 0 then begin
        exec_$mark(n);
        goto out;
      end;
    end;

  begin
    inner;
    exec_$mark(99);
  end;

begin
  keep := 77;
  mid;
  keep := 99;
out:
  exec_$mark(keep);
  exec_$mark(unit_w);
end;
