class CreateLendingHoldsAndPartners < ActiveRecord::Migration[8.1]
  def change
    create_table :lending_holds do |t|
      t.references :library, null: false, foreign_key: true
      t.text :text, null: false
      t.float :score
      t.timestamps
    end

    create_table :partners do |t|
      t.references :library, null: false, foreign_key: true
      t.string :type, null: false
      t.timestamps
    end
  end
end
