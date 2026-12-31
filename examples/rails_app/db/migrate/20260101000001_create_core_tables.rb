class CreateCoreTables < ActiveRecord::Migration[8.1]
  def change
    create_table :users do |t|
      t.string :email, null: false
      t.timestamps
    end
    add_index :users, :email, unique: true

    create_table :libraries do |t|
      t.string :name, null: false
      t.string :plan, null: false, default: "free"
      t.timestamps
    end

    create_table :enrollments do |t|
      t.references :user, null: false, foreign_key: true
      t.references :library, null: false, foreign_key: true
      t.string :role, null: false, default: "viewer"
      t.timestamps
    end

    create_table :exhibits do |t|
      t.references :library, null: false, foreign_key: true
      t.string :name, null: false
      t.string :primary_color
      t.datetime :published_at
      t.timestamps
    end

    create_table :shelves do |t|
      t.references :library, null: false, foreign_key: true
      t.string :name, null: false
      t.datetime :published_at
      t.timestamps
    end

    create_table :shelf_items do |t|
      t.references :shelf, null: false, foreign_key: true
      t.jsonb :data, null: false, default: {}
      t.timestamps
    end
  end
end
