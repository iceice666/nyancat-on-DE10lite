module mac (
  input wire clk,
  input wire reset,
  input wire [31:0] write_data,
  input wire [3:0] index,
  input wire x_we,
  input wire w_we,
  input wire clear,
  output wire signed [31:0] result
);
  reg [31:0] x_mem [15:0];
  wire signed [31:0] dot4_result;

  always @(posedge clk) begin
    if (x_we) x_mem[index] <= write_data;
  end

  dot4 u_dot4(
    .x(x_mem[index]),
    .w(write_data),
    .result(dot4_result)
  );

  acc u_acc(
    .clk(clk),
    .reset(reset), 
    .result(result), 
    .clear(clear), 
    .enable(w_we), 
    .dot4(dot4_result)
  );

endmodule
