{ Golden: codegen-patterns 5.2 "Arrays of char", its Rev 8.89 note (bead
  domain-pascal-tsb8n), and 2 bytes of an alignment attribute's pad left
  out (bead domain-pascal-1m05y).  Through a pointer a char array goes by
  longwords (cc.m68k open_include 0x54A80), into a parameter passed by
  address by bytes (obj_$get_my_obj_info 0x887CA); a 62-byte record 64
  apart in its array is copied as 62 bytes (swap_top 0x4BD74). }
module char_copy_rev889;
type
  name_t = array [1..32] of char;
  name_ptr_t = ^name_t;
  rec_t = record
    size: integer32;
    name: name_t;
  end;
  rec_ptr_t = ^rec_t;
  exp_t = [aligned(2)] record
    p: ^integer32;
    a: array [1..14] of integer32;
    k: integer;
  end;
  exps_t = array [1..4] of exp_t;
  exps_ptr_t = ^exps_t;

procedure both(p: rec_ptr_t; q: name_ptr_t); options(val_param);
begin
  p^.size := p^.size + 1;
  q^ := p^.name;
  q^[1] := 'a';
end;

procedure given(p: rec_ptr_t; out name: name_t); options(val_param);
begin
  p^.size := p^.size + 1;
  name := p^.name;
  name[1] := 'a';
end;

procedure swap(e: exps_ptr_t); options(val_param);
begin
  e^[1].k := 1;
  e^[1] := e^[2];
  e^[2].k := 2;
end;
