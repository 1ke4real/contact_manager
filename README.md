# Contact Manager

A simple command-line contact manager written in Rust.

## Features

- Add a contact (first name, last name, phone, email)
- List all contacts
- Search contacts by name, phone, or email
- Delete a contact by ID

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (edition 2024)

## Getting Started

```bash
git clone https://github.com/your-username/contact_manager.git
cd contact_manager
cargo run
```

## Usage

When you run the program, you get a menu:

```
=== Contact Manager ===
1. Add a contact
2. Show contacts
3. Search a contact
4. Delete a contact
5. Quit
```

Enter the number of the action you want to perform and follow the prompts.

## Project Structure

```
contact_manager/
├── src/
│   └── main.rs
├── Cargo.toml
└── README.md
```

## License

MIT
