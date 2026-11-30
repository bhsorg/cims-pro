import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useSetupStore } from "../stores/setup";

export interface TeacherStudentItem {
  id: number;
  student_code: string;
  full_name: string;
  course_id: number | null;
  theory_id: number | null;
  practical_id: number | null;
  course_name: string;
}

export function todayIso(): string {
  const d = new Date();
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${y}-${m}-${day}`;
}

export function isoToDmy(iso: string): string {
  const parts = iso.split("-");
  return parts.length === 3 ? `${parts[2]}-${parts[1]}-${parts[0]}` : iso;
}

export function useTeacherDb() {
  const setupStore = useSetupStore();
  const students = ref<TeacherStudentItem[]>([]);

  function getDbPath(): string {
    return setupStore.dbType === "sqlite"
      ? setupStore.sqlitePath
      : `mysql://${setupStore.mysqlUser}:${setupStore.mysqlPass}@${setupStore.mysqlHost}:${setupStore.mysqlPort}/${setupStore.mysqlDb}`;
  }

  async function fetchStudents(): Promise<TeacherStudentItem[]> {
    students.value = await invoke<TeacherStudentItem[]>("teacher_get_students", {
      dbType: setupStore.dbType,
      dbPath: getDbPath(),
    });
    return students.value;
  }

  return {
    setupStore,
    students,
    getDbPath,
    fetchStudents,
  };
}
