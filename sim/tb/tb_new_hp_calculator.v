// 由 tbgen.py 產生，請改 spec 而不是改這個檔案
// mode: comb — 組合電路：套用輸入 → 等 settle → 檢查
// CSV (sim/golden/new_hp_calculator.csv) 欄位順序:
//   alloc_size_select,hp,tos,byte2,imm16,e_new_hp,name
// 注意: sim/golden/new_hp_calculator.csv header 名稱不同 (只是提醒): new_hp≠e_new_hp
`timescale 1ns/1ps

module tb_new_hp_calculator;
  // DUT 輸入 (CSV 讀到 c_* 之後，在對的時間點才 apply)
  reg  [1:0]   alloc_size_select;
  reg  [31:0]  hp, tos;
  reg  [7:0]   byte2;
  reg  [15:0]  imm16;
  reg  [1:0]   c_alloc_size_select;
  reg  [31:0]  c_hp, c_tos;
  reg  [7:0]   c_byte2;
  reg  [15:0]  c_imm16;
  // DUT 輸出
  wire [31:0]  new_hp;
  // 期望值 (x = 不在乎)
  reg  [31:0]  e_new_hp;

  reg [8*64-1:0] name;
  reg [8*256-1:0] line;
  integer fd, n, lineno, errors, line_bad;

  new_hp_calculator u_new_hp_calculator (
    .alloc_size_select(alloc_size_select),
    .hp(hp),
    .tos(tos),
    .byte2(byte2),
    .imm16(imm16),
    .new_hp(new_hp)
  );

  // want 裡的 x/z bit 視為不在乎
  function match;
    input [31:0] got, want;
    begin
      match = ((got ^ want) === (want ^ want));
    end
  endfunction

  task check;
    input [8*6-1:0] sig;
    input [31:0] got, want;
    begin
      if (!match(got, want)) begin
        if (!line_bad)
          $display("FAIL line %0d (%0s)", lineno, name);
        line_bad = 1;
        $display("  %0s: got=%0h expected=%0h", sig, got, want);
      end
    end
  endtask

  task apply_inputs;
    begin
      alloc_size_select = c_alloc_size_select;
      hp = c_hp;
      tos = c_tos;
      byte2 = c_byte2;
      imm16 = c_imm16;
    end
  endtask

  task check_outputs;
    begin
      line_bad = 0;
      check("new_hp", new_hp, e_new_hp);
      if (line_bad) begin
        errors = errors + 1;
        $display("  in  alloc_size_select=%h hp=%h tos=%h byte2=%h imm16=%h", alloc_size_select, hp, tos, byte2, imm16);
      end
    end
  endtask

  initial begin
    alloc_size_select = 0;
    hp = 0;
    tos = 0;
    byte2 = 0;
    imm16 = 0;

    fd = $fopen("sim/golden/new_hp_calculator.csv", "r");
    if (fd == 0) begin
      $fatal(1, "cannot open sim/golden/new_hp_calculator.csv");
    end

    n = $fgets(line, fd);   // 跳過 header
    lineno = 1;
    errors = 0;

    while ($fgets(line, fd)) begin
      lineno = lineno + 1;
      n = $sscanf(line,
        "%h,%h,%h,%h,%h,%h,%s",
        c_alloc_size_select, c_hp, c_tos, c_byte2, c_imm16,
        e_new_hp, name);

      if (n == 7) begin
        apply_inputs;
        #1;
        check_outputs;
        #9;
      end else if (n > 0) begin
        $display("line %0d: parse error, got %0d of 7 fields", lineno, n);
        errors = errors + 1;
      end
    end

    $fclose(fd);
    if (errors != 0)
      $fatal(1, "done, %0d errors", errors);
    $display("done, 0 errors");
    $finish;
  end
endmodule
