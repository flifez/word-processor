<script lang="ts">
  import RibbonGroup from '../RibbonGroup.svelte';
  import ClipboardSection from '../sections/ClipboardSection.svelte';
  import FontSection from '../sections/FontSection.svelte';
  import ParagraphSection from '../sections/ParagraphSection.svelte';
  import StylesSection from '../sections/StylesSection.svelte';
  import EditingSection from '../sections/EditingSection.svelte';
  import FontDialog from '../dialogs/FontDialog.svelte';
  import ParagraphDialog from '../dialogs/ParagraphDialog.svelte';
  import StylesDialog from '../dialogs/StylesDialog.svelte';

  interface Props {
    onToggleFind: () => void;
  }

  let { onToggleFind }: Props = $props();

  let showFontDialog = $state(false);
  let showParagraphDialog = $state(false);
  let showStylesDialog = $state(false);

  let fontGroupEl = $state<HTMLElement>(null!);
  let paragraphGroupEl = $state<HTMLElement>(null!);
  let stylesGroupEl = $state<HTMLElement>(null!);

  function launchFont() {
    const opening = !showFontDialog;
    showFontDialog = false;
    showParagraphDialog = false;
    showStylesDialog = false;
    if (opening) showFontDialog = true;
  }

  function launchParagraph() {
    const opening = !showParagraphDialog;
    showFontDialog = false;
    showParagraphDialog = false;
    showStylesDialog = false;
    if (opening) showParagraphDialog = true;
  }

  function launchStyles() {
    const opening = !showStylesDialog;
    showFontDialog = false;
    showParagraphDialog = false;
    showStylesDialog = false;
    if (opening) showStylesDialog = true;
  }
</script>

<div class="home-tab">
  <RibbonGroup label="Clipboard">
    <ClipboardSection />
  </RibbonGroup>
  <RibbonGroup label="Font" onLaunch={launchFont} bind:groupEl={fontGroupEl}>
    <FontSection />
  </RibbonGroup>
  <RibbonGroup label="Paragraph" onLaunch={launchParagraph} bind:groupEl={paragraphGroupEl}>
    <ParagraphSection />
  </RibbonGroup>
  <RibbonGroup label="Styles" onLaunch={launchStyles} bind:groupEl={stylesGroupEl}>
    <StylesSection />
  </RibbonGroup>
  <RibbonGroup label="Editing">
    <EditingSection {onToggleFind} />
  </RibbonGroup>
</div>

<FontDialog
  visible={showFontDialog}
  anchorEl={fontGroupEl}
  onclose={() => showFontDialog = false}
/>
<ParagraphDialog
  visible={showParagraphDialog}
  anchorEl={paragraphGroupEl}
  onclose={() => showParagraphDialog = false}
/>
<StylesDialog
  visible={showStylesDialog}
  anchorEl={stylesGroupEl}
  onclose={() => showStylesDialog = false}
/>

<style>
  .home-tab {
    display: flex;
    height: 100%;
    padding: 0 2px;
  }
</style>
