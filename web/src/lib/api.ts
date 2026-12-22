const TOKEN_KEY = "admin_token"
const USER_ID_KEY = "admin_user_id"

export interface ApiEnvelope<T> {
  success: boolean
  data: T | null
  message?: string | null
}

export interface Paginated<T> {
  items: T[]
  total: number
}

export interface User {
  id: string
  username: string
  realName: string
  createdAt: string
  updatedAt: string
}

export interface Role {
  id: string
  name: string
  code: string
  createdAt: string
  updatedAt: string
}

export interface LoginResponse {
  id: string
  token: string
}

export interface CreateUserInput {
  username: string
  realName: string
  password: string
}

export interface UpdateUserInput {
  username?: string
  realName?: string
}

export interface ChangePasswordInput {
  oldPassword: string
  newPassword: string
}

export interface CreateRoleInput {
  name: string
  code: string
}

export interface UpdateRoleInput {
  name?: string
  code?: string
}

export class ApiError extends Error {
  status: number

  constructor(message: string, status: number) {
    super(message)
    this.name = "ApiError"
    this.status = status
  }
}

export function getToken(): string | null {
  return localStorage.getItem(TOKEN_KEY)
}

export function getStoredUserId(): string | null {
  return localStorage.getItem(USER_ID_KEY)
}

export function saveSession(session: LoginResponse) {
  localStorage.setItem(TOKEN_KEY, session.token)
  localStorage.setItem(USER_ID_KEY, session.id)
}

export function clearSession() {
  localStorage.removeItem(TOKEN_KEY)
  localStorage.removeItem(USER_ID_KEY)
}

async function request<T>(path: string, init: RequestInit = {}): Promise<T> {
  const headers = new Headers(init.headers)
  if (init.body && !headers.has("Content-Type")) {
    headers.set("Content-Type", "application/json")
  }
  const token = getToken()
  if (token) {
    headers.set("Authorization", `Bearer ${token}`)
  }

  let response: Response
  try {
    response = await fetch(path, { ...init, headers })
  } catch {
    throw new ApiError("Network error: unable to reach the server", 0)
  }

  const text = await response.text()
  let body: ApiEnvelope<T> | null = null
  if (text) {
    try {
      body = JSON.parse(text) as ApiEnvelope<T>
    } catch {
      throw new ApiError(
        response.ok ? "Invalid response from server" : text,
        response.status
      )
    }
  }

  if (!response.ok || !body || body.success === false) {
    const message =
      body?.message ?? response.statusText ?? `Request failed (${response.status})`
    if (response.status === 401 && !path.endsWith("/auth/login")) {
      clearSession()
      window.dispatchEvent(new CustomEvent("auth:unauthorized"))
    }
    throw new ApiError(message || `Request failed (${response.status})`, response.status)
  }

  return body.data as T
}

function jsonInit(method: string, body?: unknown): RequestInit {
  return {
    method,
    body: body === undefined ? undefined : JSON.stringify(body),
  }
}

export const authApi = {
  login: (username: string, password: string) =>
    request<LoginResponse>("/api/auth/login", jsonInit("POST", { username, password })),
  logout: () => request<string>("/api/auth/logout", jsonInit("POST")),
}

export const usersApi = {
  list: (page: number, pageSize: number) =>
    request<Paginated<User>>(`/api/users?page=${page}&pageSize=${pageSize}`),
  get: (id: string) => request<User>(`/api/users/${encodeURIComponent(id)}`),
  create: (input: CreateUserInput) =>
    request<User>("/api/users", jsonInit("POST", input)),
  update: (id: string, input: UpdateUserInput) =>
    request<User>(`/api/users/${encodeURIComponent(id)}`, jsonInit("PUT", input)),
  remove: (id: string) =>
    request<string>(`/api/users/${encodeURIComponent(id)}`, jsonInit("DELETE")),
  changePassword: (id: string, input: ChangePasswordInput) =>
    request<string>(
      `/api/users/${encodeURIComponent(id)}/change-password`,
      jsonInit("POST", input)
    ),
}

export const rolesApi = {
  list: () => request<Role[]>("/api/roles"),
  create: (input: CreateRoleInput) =>
    request<Role>("/api/roles", jsonInit("POST", input)),
  update: (id: string, input: UpdateRoleInput) =>
    request<Role>(`/api/roles/${encodeURIComponent(id)}`, jsonInit("PUT", input)),
  remove: (id: string) =>
    request<string>(`/api/roles/${encodeURIComponent(id)}`, jsonInit("DELETE")),
}

export function formatDate(value: string): string {
  if (!value) return "-"
  const iso = value.includes("T") ? value : value.replace(" ", "T") + "Z"
  const date = new Date(iso)
  if (Number.isNaN(date.getTime())) return value
  return date.toLocaleString()
}
