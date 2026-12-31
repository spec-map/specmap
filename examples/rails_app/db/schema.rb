# This file is auto-generated from the current state of the database. Instead
# of editing this file, please use the migrations feature of Active Record to
# incrementally modify your database, and then regenerate this schema definition.
#
# This file is the source Rails uses to define your schema when running `bin/rails
# db:schema:load`. When creating a new database, `bin/rails db:schema:load` tends to
# be faster and is potentially less error prone than running all of your
# migrations from scratch. Old migrations may fail to apply correctly if those
# migrations use external dependencies or application code.
#
# It's strongly recommended that you check this file into your version control system.

ActiveRecord::Schema[8.1].define(version: 2026_01_01_000002) do
  # These are extensions that must be enabled in order to support this database
  enable_extension "pg_catalog.plpgsql"

  create_table "enrollments", force: :cascade do |t|
    t.bigint "user_id", null: false
    t.bigint "library_id", null: false
    t.string "role", default: "viewer", null: false
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["library_id"], name: "index_enrollments_on_library_id"
    t.index ["user_id"], name: "index_enrollments_on_user_id"
  end

  create_table "exhibits", force: :cascade do |t|
    t.bigint "library_id", null: false
    t.string "name", null: false
    t.string "primary_color"
    t.datetime "published_at"
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["library_id"], name: "index_exhibits_on_library_id"
  end

  create_table "lending_holds", force: :cascade do |t|
    t.bigint "library_id", null: false
    t.text "text", null: false
    t.float "score"
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["library_id"], name: "index_lending_holds_on_library_id"
  end

  create_table "libraries", force: :cascade do |t|
    t.string "name", null: false
    t.string "plan", default: "free", null: false
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
  end

  create_table "partners", force: :cascade do |t|
    t.bigint "library_id", null: false
    t.string "type", null: false
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["library_id"], name: "index_partners_on_library_id"
  end

  create_table "shelf_items", force: :cascade do |t|
    t.bigint "shelf_id", null: false
    t.jsonb "data", default: {}, null: false
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["shelf_id"], name: "index_shelf_items_on_shelf_id"
  end

  create_table "shelves", force: :cascade do |t|
    t.bigint "library_id", null: false
    t.string "name", null: false
    t.datetime "published_at"
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["library_id"], name: "index_shelves_on_library_id"
  end

  create_table "users", force: :cascade do |t|
    t.string "email", null: false
    t.datetime "created_at", null: false
    t.datetime "updated_at", null: false
    t.index ["email"], name: "index_users_on_email", unique: true
  end

  add_foreign_key "enrollments", "libraries"
  add_foreign_key "enrollments", "users"
  add_foreign_key "exhibits", "libraries"
  add_foreign_key "lending_holds", "libraries"
  add_foreign_key "partners", "libraries"
  add_foreign_key "shelf_items", "shelves"
  add_foreign_key "shelves", "libraries"
end
