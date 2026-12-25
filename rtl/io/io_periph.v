module io_periph(input[31:0] address,
					  input clk,
					  input reset,
					  input [9:0] sw,
					  input key1,
					  input [31:0] write_data,
					  input io_we,
					  input [3:0] swap_pending,
					  input irq_accepted,
					  input io_re,
					  input vblank,
					  input halted,
					  output vblank_pending,
					  output [31:0] io_readback,
					  output wire [9:0] ledr,
					  output [7:0] hex0,
					  output [7:0] hex1,
					  output [7:0] hex2,
					  output [7:0] hex3,
					  output [7:0] hex4,
					  output [7:0] hex5,
					  output [1:0] current_task,
					  output [1:0] display_task,
					  output swap_req);

wire sel_sw,sel_key,sel_led,sel_hex0,sel_hex1,sel_hex2,sel_hex3,sel_hex4,sel_hex5,sel_current_task,sel_display_task,sel_swap_request,key1_sync;
wire swap_pending_task;
wire [9:0] led;
wire [9:0] sw_sync;
io_address_decoder u1(.address(address),.sel_sw(sel_sw),.sel_key(sel_key),.sel_led(sel_led),.sel_hex0(sel_hex0),.sel_hex1(sel_hex1),.sel_hex2(sel_hex2),.sel_hex3(sel_hex3),.sel_hex4(sel_hex4),.sel_hex5(sel_hex5),.sel_current_task(sel_current_task),.sel_display_task(sel_display_task),.sel_swap_request(sel_swap_request));
assign swap_req=sel_swap_request&io_we;
io_synchronizer u2(.clk(clk),.reset(reset),.sw(sw),.key1(key1),.sw_sync(sw_sync),.key1_sync(key1_sync));
io_register u3(.clk(clk),.reset(reset),.write_data(write_data),.io_we(io_we),.sel_led(sel_led),.sel_hex0(sel_hex0),.sel_hex1(sel_hex1),.sel_hex2(sel_hex2),.sel_hex3(sel_hex3),.sel_hex4(sel_hex4),.sel_hex5(sel_hex5),.sel_current_task(sel_current_task),.sel_display_task(sel_display_task),.led(led),.hex0(hex0),.hex1(hex1),.hex2(hex2),.hex3(hex3),.hex4(hex4),.hex5(hex5),.current_task(current_task),.display_task(display_task));
assign swap_pending_task=swap_pending[current_task];

io_readback_mux u4(.clk(clk),.reset(reset),.io_re(io_re),.sel_sw(sel_sw),.sel_key(sel_key), .sel_swap_request(sel_swap_request),.sw_sync(sw_sync),.key1_sync(key1_sync),.swap_pending_task(swap_pending_task),.io_readback(io_readback));
vblank_interrupt_controller u5(.clk(clk),.reset(reset),.vblank(vblank),.irq_accepted(irq_accepted),.vblank_pending(vblank_pending));
assign ledr[9]=halted;
assign ledr[8:0]=led[8:0];

endmodule


module io_address_decoder(input [31:0] address,
							  output reg sel_sw,		
							  output reg sel_key,	
							  output reg sel_led,
							  output reg sel_hex0,
							  output reg sel_hex1,
							  output reg sel_hex2,
							  output reg sel_hex3,
							  output reg sel_hex4,
							  output reg sel_hex5,
							  output reg sel_current_task,
							  output reg sel_display_task,
							  output reg sel_swap_request);
wire [7:0] address_8b;
assign address_8b=address[7:0];
always@(*)
begin
	sel_sw=1'b0;			
	sel_key=1'b0;
	sel_led=1'b0;
	sel_hex0=1'b0;
	sel_hex1=1'b0;
	sel_hex2=1'b0;
	sel_hex3=1'b0;
	sel_hex4=1'b0;
	sel_hex5=1'b0;
	sel_current_task=1'b0;
	sel_display_task=1'b0;
	sel_swap_request=1'b0;
	case (address_8b)
		8'h00: sel_sw=1'b1;			 
		8'h04: sel_key=1'b1;
		8'h08: sel_led=1'b1;
		8'h10: sel_hex0=1'b1;
		8'h14: sel_hex1=1'b1;
		8'h18: sel_hex2=1'b1;
		8'h1C: sel_hex3=1'b1;
		8'h20: sel_hex4=1'b1;
		8'h24: sel_hex5=1'b1;
		8'h40: sel_current_task=1'b1;
		8'h44: sel_display_task=1'b1;
		8'h48: sel_swap_request=1'b1;
	endcase
end
endmodule

module io_synchronizer(input clk,
				  input reset,
				  input [9:0] sw,
				  input key1,
				  output reg [9:0] sw_sync,
				  output reg key1_sync);
reg [9:0] sw_ff1;
reg key1_ff1;
always @(posedge clk)
begin
	if (reset)
	begin
		sw_sync<=10'b0;
		key1_sync<=1'b1;
		sw_ff1<=10'b0;
		key1_ff1<=1'b1;
	end
	else 
	begin
		sw_sync<=sw_ff1;
		sw_ff1<=sw;
		key1_sync<=key1_ff1;
		key1_ff1<=key1;
	end
end
endmodule

module io_register(input clk,
						 input reset,
						 input [31:0] write_data,
						 input io_we,
						 input sel_led,
						 input sel_hex0,
						 input sel_hex1,
						 input sel_hex2,
						 input sel_hex3,
						 input sel_hex4,
						 input sel_hex5,
						 input sel_current_task,
						 input sel_display_task,
						 output reg [9:0] led,
						 output reg [7:0] hex0,
						 output reg [7:0] hex1,
						 output reg [7:0] hex2,
						 output reg [7:0] hex3,
						 output reg [7:0] hex4,
						 output reg [7:0] hex5,
						 output reg [1:0] current_task,
						 output reg [1:0] display_task);
always @(posedge clk)
begin 
	if (reset)
	begin
		led<=10'd0;
		hex0<=8'hFF;
		hex1<=8'hFF;
		hex2<=8'hFF;
		hex3<=8'hFF;
		hex4<=8'hFF;
		hex5<=8'hFF;
		current_task<=2'd0;
		display_task<=2'd0;
	end
	else if(io_we)
	begin
		if (sel_led) led<=write_data[9:0];
		else if (sel_hex0) hex0<=write_data[7:0];
		else if (sel_hex1) hex1<=write_data[7:0];
		else if (sel_hex2) hex2<=write_data[7:0];
		else if (sel_hex3) hex3<=write_data[7:0];
		else if (sel_hex4) hex4<=write_data[7:0];
		else if (sel_hex5) hex5<=write_data[7:0];
		else if (sel_current_task) current_task<=write_data[1:0];
		else if (sel_display_task) display_task<=write_data[1:0];
	end
end
endmodule 

module io_readback_mux(input clk,
						 input reset,
						 input io_re,
						 input sel_sw,
						 input sel_key,
						 input sel_swap_request,
						 input [9:0] sw_sync,
						 input key1_sync,
						 input swap_pending_task,
						 output reg [31:0] io_readback);


always @(posedge clk)
begin
	if (reset)
	begin
		io_readback<=32'b0;
	end
	else if(io_re)
	begin
		if (sel_sw)
		begin 
			io_readback[31:10]<=22'b0;
			io_readback[9:0]<=sw_sync;
		end
		else if (sel_key)
		begin 
			io_readback[31:2]<=30'b0;
			io_readback[1]<=key1_sync;
			io_readback[0]<=1'b1;
		end
		else if (sel_swap_request)
		begin 
			io_readback[31:1]<=31'b0;
			io_readback[0]<=swap_pending_task;
		end
		else io_readback<=32'b0;
	end
end
endmodule

module vblank_interrupt_controller(input clk,
											  input reset,
											  input vblank,
											  input irq_accepted,
											  output reg vblank_pending);


always @(posedge clk)
begin
	if (reset)
	begin
		vblank_pending<=1'b0;
	end
	else
	begin
		if (vblank)
		begin
			vblank_pending<=1'b1;
		end
		else
		begin
			if (irq_accepted)
			begin
				vblank_pending<=1'b0;
			end
		end
	end
end

endmodule 
