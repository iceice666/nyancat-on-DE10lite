// 由 tbgen.py 產生，請改 spec 而不是改這個檔案
// mode: seq — 負緣套用輸入 → 正緣 DUT 取樣 → 等 settle → 檢查暫存器結果
// CSV (sim/golden/mac.csv) 欄位順序:
//   reset,write_data,index,x_we,w_we,clear,e_result,name
`timescale 1ns/1ps

module tb_mac;
  // DUT 輸入 (CSV 讀到 c_* 之後，在對的時間點才 apply)
  reg          reset, x_we, w_we, clear;
  reg  [31:0]  write_data;
  reg  [3:0]   index;
  reg          c_reset, c_x_we, c_w_we, c_clear;
  reg  [31:0]  c_write_data;
  reg  [3:0]   c_index;
  // DUT 輸出
  wire [31:0]  result;
  // 期望值 (x = 不在乎)
  reg  [31:0]  e_result;

  reg [8*64-1:0] name;
  reg [8*256-1:0] line;
  integer fd, n, lineno, errors, line_bad;

  reg clk = 0;
  always #5 clk = ~clk;

  mac u_mac (
    .clk(clk),
    .reset(reset),
    .write_data(write_data),
    .index(index),
    .x_we(x_we),
    .w_we(w_we),
    .clear(clear),
    .result(result)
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
      reset = c_reset;
      write_data = c_write_data;
      index = c_index;
      x_we = c_x_we;
      w_we = c_w_we;
      clear = c_clear;
    end
  endtask

  task check_outputs;
    begin
      line_bad = 0;
      check("result", result, e_result);
      if (line_bad) begin
        errors = errors + 1;
        $display("  in  reset=%b write_data=%h index=%h x_we=%b w_we=%b", reset, write_data, index, x_we, w_we);
        $display("      clear=%b", clear);
      end
    end
  endtask

  initial begin
    reset = 0;
    write_data = 0;
    index = 0;
    x_we = 0;
    w_we = 0;
    clear = 0;

    fd = $fopen("sim/golden/mac.csv", "r");
    if (fd == 0) begin
      $fatal(1, "cannot open sim/golden/mac.csv");
    end

    n = $fgets(line, fd);   // 跳過 header
    lineno = 1;
    errors = 0;

    while ($fgets(line, fd)) begin
      lineno = lineno + 1;
      n = $sscanf(line,
        "%h,%h,%h,%h,%h,%h,%h,%s",
        c_reset, c_write_data, c_index, c_x_we, c_w_we,
        c_clear, e_result, name);

      if (n == 8) begin
        @(negedge clk);   // 負緣改輸入，避開正緣的 race
        apply_inputs;
        @(posedge clk);   // DUT 在這個正緣取樣
        #1;          // 等 non-blocking assignment 更新完
        check_outputs;
      end else if (n > 0) begin
        $display("line %0d: parse error, got %0d of 8 fields", lineno, n);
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
