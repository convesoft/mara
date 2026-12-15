const { default: DefaultChangelogRenderer } = require("nx/release/changelog-renderer");

module.exports = class ReleaseNotes extends DefaultChangelogRenderer {
  renderVersionTitle() {
    if (this.changelogEntryVersion !== "0.4.0") return super.renderVersionTitle();

    // Omit the current date so recovery on another day reproduces the preview.
    return `## 0.4.0

### Upgrading from 0.3.0

Mara 0.4.0 requires Node 26.1.0 or later and Linux x64 or arm64 with glibc 2.35 or later. Rule evaluation requires Landlock.

On macOS arm64, pin \`@convesoft/mara@0.3.0\` exactly and keep projects unconverted until native support returns.

On Linux, follow the [migration steps](https://github.com/convesoft/mara/blob/v0.4.0/docs/migration.mara.md#steps). Conversion rewrites files in place.

1. Stop all 0.3.0 clients. Commit the project and back up untracked and ignored files outside the checkout.
2. Install 0.4.0 and run \`mara project convert\`. Review the conversion report and restore omitted checks and links.
3. Run \`mara schema validate\` and \`mara project validate\`. Resolve errors and commit the conversion.
4. Remove obsolete 0.3.0 files in a separate commit and run \`mara project validate\` again.`;
  }
};
