{ Execution test (gprlib gap 181, bead domain-pascal-ni2n; codegen-patterns
  6, "Deeper nesting"): the frames two and three levels out, loaded once
  at the entry: through a routine called by its parent only (the frame
  pointer it saved) and through one a sibling calls or that calls itself
  (its link slot), around calls that change the outer variables.

  call: OF_$RUN
  warns: best effort (not byte-identical)
  expect:
    11
    20
    4
    27
    1
    2
    3
    6
}
module outer_frames;
%include 'exec.ins.pas';

procedure work(in n: integer);
var
  v, calls: integer;

  procedure one(k: integer);
  var
    w: integer;

    procedure two;

      procedure three;
      begin
        v := v + w;
        calls := calls + 1;
        w := w + 1;
        v := v + w;
      end;

    begin
      v := v + w;
      three;
      v := v + w;
    end;

  begin
    w := k;
    two;
  end;

  procedure other;
  begin
    one(2);
  end;

  { Called by its parent only, and its nested routine too. }
  procedure plain;

    procedure inner;
    begin
      v := v + 1;
      other;
      v := v - calls;
      calls := calls + 1;
    end;

  begin
    inner;
    calls := calls + 1;
  end;

begin
  v := n;
  calls := 0;
  one(1);
  exec_$log_l(v);
  plain;
  exec_$log_l(v);
  exec_$log_l(calls);
  one(1);
  exec_$log_l(v + 1);
end;

procedure deep(in n: integer);
var
  total: integer;

  procedure walk(d: integer);
  var
    here: integer;

    procedure note;
    begin
      exec_$log_l(here);
      total := total + here;
      here := here + 100;
    end;

  begin
    here := d;
    if d > 1 then walk(d - 1);
    note;
  end;

begin
  total := 0;
  walk(n);
  exec_$log_l(total);
end;

procedure of_$run;
begin
  work(5);
  deep(3);
end;
