# PartyVan

Handle multiple Google Meet instances from one place.

## Installation

Install latest Node.js (`20.x.x` or later). We suggest using [NVM](https://github.com/nvm-sh/nvm).

[Install](https://dioxuslabs.com/learn/0.7/getting_started/) Rust and Dioxus.

## Building

You need a Google Chrome plugin and desktop application.

### Chrome plugin

Build plugin and copy into [target/chrome-plugins/google-meet-party/](./target/chrome-plugins/google-meet-party/) directory.

```bash
cargo build --package google-meet-party
```

Now you can install it to Google Chrome by enabling "Developer Mode" and then via "Load unpacked" button.

### Desktop application

```bash
dx build --package partyvan --release
```

## Development

Desktop application sources are available at [apps/partyvan/](./apps/partyvan/). Google Chrome plugin sources are stored in [chrome-plugins/google-meet-party/](./chrome-plugins/google-meet-party/).

### Desktop App

```bash
dx serve --package partyvan
```

### Chrome plugin

```
cd chrome-plugins/google-meet-party
npm install
npm run build
```

The plugin will be available at [chrome-plugins/google-meet-party/dist/](./chrome-plugins/google-meet-party/dist/).

Alternatively, you can build your plugin via:

```bash
cargo build --package google-meet-party
```

In the latter case you can instal the plugin from [target/chrome-plugins/google-meet-party/](./target/chrome-plugins/google-meet-party/).

## Acknowledgements

Created using [Dioxus](https://dioxuslabs.com/learn/0.7/).

Thanks to:

- [Game Icons](https://game-icons.net/) for a nice favicon.
- [Walter Tay](https://waltertay.com/) for [Img2Icns](https://img2icns.com/) converter.
- [ArgSoftware](https://arg.software/) for a React/TypeScript [tutorial](https://arg-software.medium.com/building-a-chrome-extension-with-react-and-vite-a-modern-developers-guide-83f98ee937ed) for building Chrome Plugins.
