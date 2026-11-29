import { defineStore } from 'pinia'

interface AuthState {
  isAuthenticated: boolean
  user: {
    id: number
    student_code: string
    first_name: string
    middle_name: string | null
    last_name: string
    avatar: string | null
    gender?: string
    login_id: string
    role_id?: number
    login_history_id?: number | null
    daily_lab_minutes?: number | null
    used_today_minutes?: number
    remaining_lab_seconds?: number | null
  } | null
}

export const useAuthStore = defineStore('auth', {
  state: (): AuthState => ({
    isAuthenticated: false,
    user: null
  }),
  
  actions: {
    loginSuccess(userData: any) {
      this.isAuthenticated = true
      this.user = userData
    },
    
    logout() {
      this.isAuthenticated = false
      this.user = null
    }
  }
})