'use server';
export async function save(data) {
  db.insert(data);
