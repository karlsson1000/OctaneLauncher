<script lang="ts">
  import { invoke } from "@tauri-apps/api/core"
  import type { Instance } from "../../../../types"
  import { getMinecraftVersion } from "../../../../lib/version"
  import VersionDropdown from "./version-dropdown.svelte"

  let { instance, onInstanceUpdated, onAlert, onConfirm }: {
    instance: Instance
    onInstanceUpdated: () => void
    onAlert: (alert: { isOpen: boolean; title: string; message: string; type: "warning" | "danger" | "success" | "info" }) => void
    onConfirm: (confirm: { isOpen: boolean; title: string; message: string; type: "warning" | "danger" | "success" | "info"; onConfirm: () => void }) => void
  } = $props()

  let minecraftVersions = $state<string[]>([])
  let selectedMinecraftVersion = $state("")
  let isLoadingVersions = $state(false)
  let isUpdatingVersion = $state(false)

  async function loadMinecraftVersions() {
    isLoadingVersions = true
    try {
      const versions = await invoke<string[]>("get_minecraft_versions_by_type", { versionType: "release" })
      minecraftVersions = versions
    } catch (error) {
      onAlert({ isOpen: true, title: "An error occurred", message: `Failed to load Minecraft versions: ${String(error)}`, type: "danger" })
    } finally {
      isLoadingVersions = false
    }
  }

  function handleVersionSelect(newVersion: string) {
    if (!newVersion || newVersion === getMinecraftVersion(instance)) {
      return
    }

    onConfirm({
      isOpen: true,
      title: "Update Minecraft Version",
      message: `Are you sure you want to update this instance to Minecraft ${newVersion}?\n\nThis will download the new version and update the instance. Your worlds and settings will be preserved.`,
      type: "warning",
      onConfirm: async () => {
        selectedMinecraftVersion = newVersion
        isUpdatingVersion = true
        try {
          await invoke("update_instance_minecraft_version", { instanceName: instance.name, newMinecraftVersion: newVersion })
          onInstanceUpdated()
        } catch (error) {
          onAlert({ isOpen: true, title: "An error occurred", message: `Failed to update Minecraft version: ${String(error)}`, type: "danger" })
          selectedMinecraftVersion = getMinecraftVersion(instance)
        } finally {
          isUpdatingVersion = false
        }
      }
    })
  }

  $effect(() => {
    selectedMinecraftVersion = getMinecraftVersion(instance)
    loadMinecraftVersions()
  })
</script>

<VersionDropdown
  id="minecraft-version-btn"
  label="Minecraft Version"
  loading={isLoadingVersions}
  updating={isUpdatingVersion}
  disabled={isUpdatingVersion}
  buttonText={selectedMinecraftVersion}
  items={minecraftVersions.map((v) => ({ key: v, label: v }))}
  selectedKey={selectedMinecraftVersion}
  onSelect={handleVersionSelect}
/>
