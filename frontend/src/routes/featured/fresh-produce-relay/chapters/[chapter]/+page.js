import { resolve } from "$app/paths";
import { error, redirect } from "@sveltejs/kit";
import { chapters } from "../../../fresh_produce_relay/chapters.js";

export function entries() {
  return chapters.map(({ id }) => ({ chapter: id }));
}

/** @type {import("./$types").PageLoad} */
export function load({ params }) {
  const chapter = chapters.find(({ id }) => id === params.chapter);
  if (!chapter) error(404, "指定された章が見つかりません。");

  redirect(308, resolve("/featured/fresh_produce_relay/chapters/[chapter]", { chapter: chapter.id }));
}
