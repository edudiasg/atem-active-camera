# ATEM Active Camera Monitor

A simple GUI application built with Rust that monitors and displays the active camera input on a Blackmagic ATEM video switcher.

## Features

- Real-time monitoring of the program input on ATEM switchers
- Visual indicator showing which camera is currently active
- Clean, responsive GUI built with egui
- Automatic reconnection and state updates

## Requirements

- Rust 1.70 or later
- A Blackmagic ATEM video switcher on the network

## Installation

1. Clone the repository:

   ```bash
   git clone https://github.com/edudiasg/atem-active-camera.git
   cd atem-active-camera
   ```

2. Build the project:
   ```bash
   cargo build --release
   ```

## Usage

1. Ensure your ATEM switcher is connected to the network and powered on.

2. Update the IP address in `src/main.rs` if necessary:

   ```rust
   const ATEM_IP: &str = "192.168.0.1"; // Replace with your ATEM's IP address
   ```

3. Run the application:

   ```bash
   cargo run --release
   ```

4. The GUI will appear showing the current active camera. Green indicates the active camera, gray indicates inactive cameras.

## Configuration

- **ATEM IP Address**: Modify the `ATEM_IP` constant in `src/main.rs` to match your ATEM switcher's IP address.
- **Inputs to Display**: Adjust the `inputs_to_show` vector in the main function to show only the cameras you want to monitor.

## How It Works

The application connects to the ATEM switcher using the ATEM protocol and continuously polls the current program input. The GUI updates in real-time to reflect which camera is currently active on the program output.

## Dependencies

- `atem-rs`: ATEM protocol implementation
- `tokio`: Asynchronous runtime
- `eframe`/`egui`: GUI framework
- `anyhow`: Error handling

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under the MIT License - see the LICENSE file for details.
