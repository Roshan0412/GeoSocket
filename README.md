# Regionally Distributed WebSocket Communication System

A scalable, regionally distributed WebSocket system written in Rust. This project demonstrates how to route clients to the nearest region and enable seamless inter-region communication using Redis Pub/Sub as a messaging layer.

## Architecture

*   **Regional WebSocket Servers**: Independent clusters handling local connections.
*   **Inter-Region Messaging**: Redis Pub/Sub is used to forward messages between regions.
*   **Presence Management**: Redis is used to track which region a user is connected to.
*   **Security**: TLS for secure connections (WSS) and JWT for authentication.

### Message Flow
1.  A client sends a message to its connected WebSocket server.
2.  The server determines whether the recipient is connected locally or in another region.
3.  If the recipient is in another region, the message is forwarded through the inter-region messaging layer (Redis).
4.  The target region’s WebSocket server delivers the message to the recipient.

## Prerequisites

*   **Rust & Cargo**: [Install Rust](https://www.rust-lang.org/tools/install)
*   **Docker**: For running Redis.
*   **OpenSSL**: For generating self-signed TLS certificates.
*   **Python 3**: For generating JWT tokens (requires `pyjwt`).
*   **wscat**: A WebSocket client for testing (`npm install -g wscat`).

## Setup Guide

### 1. Infrastructure (Redis)

Start a Redis instance using Docker to handle presence and inter-region messaging:

```bash
docker run -d -p 6379:6379 --name redis-server redis

# OR if the container already exists
docker start redis-server
```

### 2. Security Setup (TLS)

Generate self-signed certificates for secure WebSocket (WSS) communication:

```bash
openssl req -x509 -newkey rsa:4096 -keyout key.rsa -out cert.pem -days 365 -nodes -subj "/CN=localhost"
```

### 3. Authentication (JWT)

Install the Python JWT library to generate test tokens:

```bash
python -m pip install pyjwt
```

Generate tokens for test users (valid for 1 hour):

```bash
# Generate Token for user1
python -c "import jwt, time; print('Token for user1:', jwt.encode({'sub': 'user1', 'exp': int(time.time()) + 3600}, 'supersecretkey', algorithm='HS256'))"

# Generate Token for user2
python -c "import jwt, time; print('Token for user2:', jwt.encode({'sub': 'user2', 'exp': int(time.time()) + 3600}, 'supersecretkey', algorithm='HS256'))"
```

*Note: The default secret key configured in `src/args.rs` is `supersecretkey`.*

## Running the Application

Open two terminal windows to simulate two different regions.

**Terminal 1: Region 1 (US-East)**
Runs on port 3030.

```bash
cargo run -- --region us-east --port 3030 --cert-path cert.pem --key-path key.rsa
```

**Terminal 2: Region 2 (EU-West)**
Runs on port 3031.

```bash
cargo run -- --region eu-west --port 3031 --cert-path cert.pem --key-path key.rsa
```

## Usage / Testing

Use `wscat` to connect clients to different regions and exchange messages.

**1. Connect User 1 to US-East**

```bash
# Replace <PASTE_TOKEN_USER1> with the token generated in step 3
wscat -n -c "wss://127.0.0.1:3030/ws?token=<PASTE_TOKEN_USER1>"
```

**2. Connect User 2 to EU-West**

```bash
# Replace <PASTE_TOKEN_USER2> with the token generated in step 3
wscat -n -c "wss://127.0.0.1:3031/ws?token=<PASTE_TOKEN_USER2>"
```

**3. Send a Message**

From User 1's terminal (US-East), send a message to User 2 (EU-West):

```json
{"to_user_id": "user2", "content": "Hello from US to EU"}
```

User 2 should receive the message in their terminal instantly.