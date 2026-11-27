{ Golden: codegen-patterns 2, "Size-class layout" (`--size-class-layout`),
  mirroring SR10.2 /com/siorf (Apollo's siorf.pas): the program's variables
  by size class, each class in reverse declaration order (the data block,
  A5 0x100CC: `i,j` at +0xD42, +0xD40; `format`, declared first of the
  byte class, last at +0xD66), and the routines' locals the same way
  going down below the link slot (exists 0x9564: `len` -8, `p` -12,
  declared p, len; processfile 0x9A42: the longwords from -8 down, then
  the word, then the booleans). }
program size_class;

type string_t = array[1..256] of char;

var
  status: integer32;
  format: char;
  filename: string_t;
  i, j: integer;
  goteof: boolean;

procedure ms_$probe(in p: univ_ptr; in n: integer32; out len: integer32); extern;

function exists: boolean;
var
  p: univ_ptr;
  len: integer32;
begin
  p := addr(filename);
  ms_$probe(p, 256, len);
  exists := len <> 0;
end;

procedure processfile;
var
  uasc_file: boolean;
  new_len_mapped, filepos: integer32;
  len: integer;
  created_file: boolean;
begin
  ms_$probe(addr(filename), 256, new_len_mapped);
  ms_$probe(addr(filename), 0, filepos);
  len := i;
  created_file := exists;
  uasc_file := format = 'u';
  if created_file and uasc_file then
    status := new_len_mapped + filepos + len;
end;

begin
  i := 1;
  j := 2;
  format := 'u';
  goteof := false;
  processfile;
end.
