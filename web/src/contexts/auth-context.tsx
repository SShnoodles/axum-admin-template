import * as React from "react"

import { authApi, clearSession, getToken, getStoredUserId, saveSession } from "@/lib/api"

interface AuthContextValue {
  isAuthenticated: boolean
  userId: string | null
  login: (username: string, password: string) => Promise<void>
  logout: () => Promise<void>
}

const AuthContext = React.createContext<AuthContextValue | undefined>(undefined)

export function AuthProvider({ children }: { children: React.ReactNode }) {
  const [token, setToken] = React.useState<string | null>(() => getToken())
  const [userId, setUserId] = React.useState<string | null>(() => getStoredUserId())

  React.useEffect(() => {
    const handleUnauthorized = () => {
      setToken(null)
      setUserId(null)
    }
    window.addEventListener("auth:unauthorized", handleUnauthorized)
    return () => window.removeEventListener("auth:unauthorized", handleUnauthorized)
  }, [])

  const login = React.useCallback(async (username: string, password: string) => {
    const result = await authApi.login(username, password)
    saveSession(result)
    setToken(result.token)
    setUserId(result.id)
  }, [])

  const logout = React.useCallback(async () => {
    try {
      await authApi.logout()
    } catch {
      // Clear the local session even if the server request fails.
    } finally {
      clearSession()
      setToken(null)
      setUserId(null)
    }
  }, [])

  const value = React.useMemo(
    () => ({
      isAuthenticated: Boolean(token),
      userId,
      login,
      logout,
    }),
    [token, userId, login, logout]
  )

  return <AuthContext.Provider value={value}>{children}</AuthContext.Provider>
}

export function useAuth() {
  const context = React.useContext(AuthContext)
  if (!context) {
    throw new Error("useAuth must be used within an AuthProvider")
  }
  return context
}
