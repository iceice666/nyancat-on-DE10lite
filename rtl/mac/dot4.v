module dot4 (
  input  wire [31:0] w,
  input  wire [31:0] x,
  output wire signed [31:0] result
);
  assign result = $signed(w[31:24]) * $signed(x[31:24]) 
                + $signed(w[23:16]) * $signed(x[23:16]) 
                + $signed(w[15:8] ) * $signed(x[15:8] )
                + $signed(w[7:0]  ) * $signed(x[7:0]  );
endmodule

