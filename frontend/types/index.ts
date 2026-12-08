export interface Instance {
  name: string
  version: string
  loader: string | null
  loader_version: string | null
  last_played: string | null
  icon_path: string | null
  total_playtime_seconds?: number
}

export interface FabricVersion {
  version: string
  stable: boolean
}

export interface NeoForgeVersion {
  minecraft_version: string
  neoforge_version: string
  full_version: string
}

export interface ForgeVersion {
  minecraft_version: string
  forge_version: string
  full_version: string
}

export interface LauncherSettings {
  memory_mb: number
  java_path: string | null
  java_args?: string | null
  auto_navigate_to_console?: boolean
  theme?: string
  default_tab?: string
  cat_mode?: boolean
  discord_rpc?: boolean
  background_darkness?: number
  background_blur?: number
  status_privacy?: boolean
}

export interface ModrinthSearchResult {
  hits: ModrinthProject[]
  total_hits: number
}

export interface ModrinthProject {
  project_id: string
  slug: string
  author: string
  title: string
  description: string
  categories: string[]
  downloads: number
  icon_url: string | null
}

export interface ConsoleLog {
  instance: string
  type: "stdout" | "stderr"
  message: string
}

export interface ModrinthProjectDetails {
  id: string
  slug?: string
  title: string
  description: string
  body: string
  downloads: number
  categories: string[]
  icon_url: string | null
}

export interface ModrinthVersion {
  id: string
  name: string
  version_number: string
  version_type: string
  files: ModrinthFile[]
  game_versions: string[]
  loaders: string[]
}

interface ModrinthFile {
  hashes: {
    sha1: string
  }
  url: string
  filename: string
  primary: boolean
}

export interface ModFile {
  filename: string
}

export interface ModFileWithMetadata {
  filename: string
  size: number
  name: string | null
  icon_url: string | null
  disabled: boolean
}

export interface AccountInfo {
  uuid: string
  username: string
  is_active: boolean
}

export interface UpdateInfo {
  new_version: string
}

interface PlayerInfo {
  name: string
  uuid: string | null
}

export interface ServerInfo {
  name: string
  address: string
  port: number
  status: "online" | "offline" | "unknown"
  players_online?: number
  players_max?: number
  players_list?: PlayerInfo[]
  version?: string
  motd?: string
  motd_html?: string[]
  favicon?: string
  last_checked?: number
  ping?: number
}

export interface McSrvStatResponse {
  online: boolean
  port?: number
  version?: string
  protocol?: {
    version: number
    name?: string
  }
  icon?: string
  motd?: {
    clean?: string[]
    html?: string[]
  }
  players?: {
    online: number
    max: number
    list?: PlayerInfo[]
  }
}

export interface Screenshot {
  path: string
  filename: string
  instance_name: string
  timestamp: number
  size: number
}

export interface RecentSkin {
  url: string
  variant: "classic" | "slim"
  timestamp: number
}

export interface Cape {
  id: string
  state: string
  url: string
  alias: string
}

export interface TrashItem {
  id: string
  original_name: string
  original_type: string
  moved_at: string
  size: number
}

export interface SystemInfo {
  total_memory_mb: number
  available_memory_mb: number
}

export interface StorageCategory {
  name: string
  size_bytes: number
}

type FriendStatus = "online" | "offline" | "ingame"

export interface Friend {
  uuid: string
  username: string
  status: FriendStatus
  current_instance: string | null
}

type RequestStatus = "pending" | "accepted" | "rejected"

export interface FriendRequest {
  id: string
  from_username: string
  status: RequestStatus
}

export interface CurseforgeSearchResult {
  data: CurseforgeHit[]
  pagination: CurseforgePagination
}

interface CurseforgePagination {
  totalCount: number
}

export interface CurseforgeHit {
  id: number
  name: string
  slug: string
  summary: string
  downloadCount: number
  logo: CurseforgeModAsset | null
  authors: CurseforgeModAuthor[]
  categories: CurseforgeCategory[]
}

interface CurseforgeModAsset {
  thumbnailUrl: string
}

interface CurseforgeModAuthor {
  name: string
}

interface CurseforgeCategory {
  name: string
}

export interface CurseforgeModDetail {
  id: number
  name: string
  description: string
  logo: CurseforgeModAsset | null
  authors: CurseforgeModAuthor[]
}

export interface CurseforgeGetModFilesResult {
  data: CurseforgeFile[]
}

export interface CurseforgeFile {
  id: number
  modId: number
  fileName: string
  releaseType: number
  fileLength: number
  hashes: CurseforgeFileHash[]
  downloadUrl: string | null
}

interface CurseforgeFileHash {
  value: string
  algo: number
}

export interface ImportableInstance {
  source: "prism" | "modrinth" | "curseforge"
  name: string
  path: string
  mc_version: string | null
  loader: string | null
  loader_version: string | null
  size_bytes: number
  icon_path: string | null
}