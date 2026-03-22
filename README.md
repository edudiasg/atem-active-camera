# ATEM Active Camera Monitor

A web-based application that monitors and displays the active camera input on a Blackmagic ATEM video switcher. The application provides both a REST API and a simple web interface for real-time camera monitoring.

## Features

- Real-time monitoring of the program input on ATEM switchers
- REST API endpoint for camera status (`/status`)
- Simple web interface showing active camera with visual indicators
- Automatic reconnection and state updates
- Lightweight web server built with Axum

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

3. Run the server:

   ```bash
   cargo run --release
   ```

4. Open your web browser and navigate to `http://localhost:3000` to view the camera monitor.

## API

The application provides a REST API endpoint:

### GET /status

Returns the current program input as JSON:

```json
{
  "program_input": 1
}
```

## Configuration

- **ATEM IP Address**: Modify the `ATEM_IP` constant in `src/main.rs` to match your ATEM switcher's IP address.
- **Server Port**: The server runs on port 3000 by default. Modify the bind address in `main.rs` to change this.

## How It Works

The application connects to the ATEM switcher using the ATEM protocol and continuously monitors the current program input. The web server provides:

- A REST API endpoint (`/status`) that returns the current active camera
- A static HTML page that polls the API and displays camera status with visual indicators (green for active, gray for inactive)

## Dependencies

- `atem-rs`: ATEM protocol implementation
- `tokio`: Asynchronous runtime
- `axum`: Web framework
- `serde`: JSON serialization
- `anyhow`: Error handling

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under the MIT License - see the LICENSE file for details.
