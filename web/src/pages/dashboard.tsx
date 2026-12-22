import * as React from "react"
import { Link } from "react-router-dom"
import { Activity, Shield, Users } from "lucide-react"

import { rolesApi, usersApi } from "@/lib/api"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"

export default function DashboardPage() {
  const [totalUsers, setTotalUsers] = React.useState<number | null>(null)
  const [totalRoles, setTotalRoles] = React.useState<number | null>(null)
  const [apiStatus, setApiStatus] = React.useState<"checking" | "online" | "offline">("checking")

  React.useEffect(() => {
    let cancelled = false
    usersApi
      .list(1, 1)
      .then((res) => {
        if (!cancelled) setTotalUsers(res.total)
      })
      .catch(() => {
        if (!cancelled) setTotalUsers(null)
      })
    rolesApi
      .list()
      .then((res) => {
        if (!cancelled) setTotalRoles(res.length)
      })
      .catch(() => {
        if (!cancelled) setTotalRoles(null)
      })
    fetch("/health")
      .then((res) => res.text())
      .then((text) => {
        if (!cancelled) setApiStatus(text.trim() === "OK" ? "online" : "offline")
      })
      .catch(() => {
        if (!cancelled) setApiStatus("offline")
      })
    return () => {
      cancelled = true
    }
  }, [])

  return (
    <div className="flex flex-col gap-6">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight">Dashboard</h1>
        <p className="text-sm text-muted-foreground">Overview of your administration resources.</p>
      </div>
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <Link to="/users">
          <Card className="h-full transition-colors hover:bg-muted/40">
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium">Users</CardTitle>
              <Users className="size-4 text-muted-foreground" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold">{totalUsers ?? "—"}</div>
              <CardDescription>Registered accounts. Click to manage users.</CardDescription>
            </CardContent>
          </Card>
        </Link>
        <Link to="/roles">
          <Card className="h-full transition-colors hover:bg-muted/40">
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium">Roles</CardTitle>
              <Shield className="size-4 text-muted-foreground" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold">{totalRoles ?? "—"}</div>
              <CardDescription>Defined roles. Click to manage roles.</CardDescription>
            </CardContent>
          </Card>
        </Link>
        <Card>
          <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
            <CardTitle className="text-sm font-medium">API Status</CardTitle>
            <Activity className="size-4 text-muted-foreground" />
          </CardHeader>
          <CardContent>
            <div className="flex items-center gap-2 text-2xl font-bold">
              <span
                className={
                  apiStatus === "online"
                    ? "size-2.5 rounded-full bg-emerald-500"
                    : apiStatus === "offline"
                      ? "size-2.5 rounded-full bg-destructive"
                      : "size-2.5 rounded-full bg-muted-foreground"
                }
              />
              {apiStatus === "checking" ? "Checking" : apiStatus === "online" ? "Healthy" : "Offline"}
            </div>
            <CardDescription>Backend /health endpoint status.</CardDescription>
          </CardContent>
        </Card>
      </div>
    </div>
  )
}
