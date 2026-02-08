<script lang="ts">
  import RibbonTabBar from './RibbonTabBar.svelte';
  import HomeTab from './tabs/HomeTab.svelte';

  interface Props {
    onToggleFind: () => void;
  }

  let { onToggleFind }: Props = $props();
</script>

<div class="ribbon">
  <RibbonTabBar />
  <div class="ribbon-content">
    <HomeTab {onToggleFind} />
  </div>
</div>

<style>
  .ribbon {
    background: #f8f9fa;
    border-bottom: 1px solid #c0c0c0;
    user-select: none;
  }

  .ribbon-content {
    height: 82px;
    position: relative;
    overflow: visible;
  }
</style>
