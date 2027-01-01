
module acc (
  input wire clk,
  input wire reset,
  input wire enable,
  input wire clear,

  input wire signed [31:0] dot4,
  output reg signed [31:0] result
);

  always @(posedge clk) begin
    if (reset || clear) result <= 0;
    else if (enable) result <= result + dot4;
  end
endmodule
