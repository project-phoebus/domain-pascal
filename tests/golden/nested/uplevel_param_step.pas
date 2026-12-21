{ Golden: codegen-patterns 8, "`x := x + y`": a step by a constant through
  the enclosing routine's by-address parameter is loaded, stepped and
  stored, the pointer fetched twice (0xE398AA, 0xE39DEC, 0xE6AA0E;
  /sys/boot_shell note_failure 0x80B0AC; bead domain-pascal-ylg4s). }
module uplevel_param_step;

procedure outer(out count: integer);

  procedure note;
  begin
    count := count + 1;
  end;

begin
  count := 0;
  note;
end;
