// Fonts are bundled, never fetched: ChamTerm makes no network requests (requirements, section 5).
import "@fontsource/noto-sans/400.css";
import "@fontsource/noto-sans/500.css";
import "@fontsource/noto-sans/700.css";
import "@fontsource/noto-sans/400-italic.css";
import "@fontsource/noto-sans/500-italic.css";
import "@fontsource/noto-sans/700-italic.css";
import "material-symbols/outlined.css";

// Registers every cw-* element; the stylesheet sizes them before they load.
import "@materia-technologies-inc/chameleon-components-web";
import "@materia-technologies-inc/chameleon-components-web/chameleon.css";
import { generateThemeCssFromHex } from "@materia-technologies-inc/chameleon-components-web";

import "./styles.css";
import { startTerminal } from "./terminal";

// One theme from one seed color; `system` follows the operating system's light or dark setting.
const theme = generateThemeCssFromHex("#6750a4");
const sheet = new CSSStyleSheet();
sheet.replaceSync(theme.system);
document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];

void startTerminal(document.getElementById("terminal") as HTMLElement);
