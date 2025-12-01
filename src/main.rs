use sha2::{Sha256, Digest};
use std::collections::HashMap;
use std::collections::HashSet;


#[derive(Debug, Clone)]
pub struct UTXO {
    pub id: String,
    pub owner: String,
    pub amount: u64, 
}

#[derive(Debug, Clone)]
pub struct Input {
    pub utxo_id: String,
}

#[derive(Debug, Clone)]
pub struct Output {
    pub owner: String,
    pub amount: u64,
}

pub struct Transaction {
    pub inputs: Vec<Input>,
    pub outputs: Vec<Output>,
}

pub trait Serializable {

    fn serialize(&self) -> Vec<u8>;
}

pub fn serialize_string(s: &String) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.push(s.len() as u8);
    bytes.extend_from_slice(s.as_bytes());
    bytes
}

pub fn serialize_u64(n: u64) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend(n.to_be_bytes());
    bytes
}

impl Serializable for UTXO {
    fn serialize(&self) -> Vec<u8> {
        let mut output = Vec::new();
        output .extend(serialize_string(&self.id));
        output .extend(serialize_string(&self.owner));
        output .extend(serialize_u64(self.amount));
        output
    }
}

impl Serializable for Input {
    fn serialize(&self) -> Vec<u8> {
        let mut output = Vec::new();
        output.extend(serialize_string(&self.utxo_id));
        output
    }

}

impl Serializable for Output {
    fn serialize(&self) -> Vec<u8> {
        let mut output = Vec::new();
        output.extend(serialize_string(&self.owner));
        output.extend(serialize_u64(self.amount));
        output
    }

}

impl Serializable for Transaction {
    fn serialize(&self) -> Vec<u8> {
        let mut output = Vec::new();
        
        output.push(self.inputs.len() as u8);
        for i  in &self.inputs {
            output.extend(i.serialize())
        }

        output.push(self.outputs.len() as u8);
        for o in &self.outputs {
            output.extend(o.serialize());
        }

        output

    }
}

pub fn hash_bytes(data: &Vec<u8>) ->Vec<u8> {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize().to_vec()
    
}

pub fn merkle_root(txns: &Vec<Transaction>) -> Vec<u8> {

    if txns.is_empty() {
        return vec![];
    }

    let mut roots: Vec<Vec<u8>> = txns
    .iter()
    .map(|tx|hash_bytes(&tx.serialize()))
    .collect();

    while roots.len() > 1 {

        let mut new_roots = Vec::new();
        let mut i = 0;

        while i < roots.len() {
            let left = &roots[i];

            let right = if i + 1 > roots.len() {
                &roots[i+1]
            } else 
            {
             &roots[i]
            };

            let mut combine = Vec::new();
            combine.extend(left);
            combine.extend(right);
            new_roots.push(hash_bytes(&combine));

            i = i + 2;

        }

        roots = new_roots;

    }

    roots[0].clone()
        

}

pub struct UTXOSet {
    pub map: HashMap<String, UTXO>,
}

impl UTXOSet {

    pub fn new() -> Self {
        Self{
            map: HashMap::new(),
        }

    }

    pub fn insert(&mut self, utxo: UTXO){

        self.map.insert(utxo.id.clone(), utxo);

    }
    pub fn remove(&mut self, id: &String) {

        self.map.remove(id);

    }

    pub fn get(&self, id: &String) -> Option<&UTXO>{

        self.map.get(id)

    }

    pub fn validate_transaction(
        &self,
        tx: &Transaction,
        sender: &String
    ) -> Result<(), Error> {

        let mut inputs_claimed = HashSet::new();
        let mut total_input_amount = 0;
        let mut total_output_amount = 0;

        for input in &tx.inputs {
            if inputs_claimed.contains(&input.utxo_id) {
                return Err(Error::DuplicateInput);
            }
            inputs_claimed.insert(input.utxo_id.clone());

            let utxo = match self.get(&input.utxo_id) {
                Some(utxo) => utxo,
                None => return Err(Error::InputNotFound),
            };

            if &utxo.owner != sender {
                return Err(Error::InputNotOwned);
            }

            total_input_amount += utxo.amount;
        }

        for output in &tx.outputs {
            if output.amount == 0 || output.owner.is_empty() {
                return Err(Error::InvalidOutput);
            }

            total_output_amount += output.amount;
        }

        if total_input_amount != total_output_amount {
            return Err(Error::AmountMismatch);
        }

        Ok(())

    }

    pub fn apply_transaction(
        &mut self,
        tx: &Transaction,
        sender: &String
        ) -> Result<(), Error> {

        self.validate_transaction(tx, sender)?;

        for input in &tx.inputs {
            self.remove(&input.utxo_id);
        }

        let tx_in_bytes = tx.serialize();
        for (index, output) in tx.outputs.iter().enumerate() {
            let mut data = tx_in_bytes.clone();

            data.extend(&(index as u64).to_be_bytes());

            let id = hex::encode(hash_bytes(&data));

            let new_utxo = UTXO {
                id,
                owner: output.owner.clone(),
                amount: output.amount,
            };

            self.insert(new_utxo);
        }

        Ok(())


    }

    pub fn apply_block(
        &mut self,
        block: &Block,
        sender: &String
    ) -> Result<(), Error> {

        for tx in &block.transactions {
            self.apply_transaction(tx, sender)?;
        }

        Ok(())  
    }

}




fn main() {

    let previous_tx_id  = [1u8; 32];

    let input = Transaction {
        inputs: vec![
            Input {
                utxo_id: hex::encode(previous_tx_id),
            }
        ],
        outputs: vec![
            Output {
                owner: "Alice".to_string(),
                amount: 50,
            },
            Output {
                owner: "Bob".to_string(),
                amount: 30,
            },
        ],
    };

    let block = Block::new(
        1,
        vec![0u8; 32],
        vec![input],
    );

    println!("Block hash: {}", hex::encode(block.hash()));
    println!("Merkle root: {}", hex::encode(block.merkle_root));
    println!("Number of transactions: {}", block.transactions.len());


}

pub enum Error {
    InputNotFound,
    InputNotOwned,
    DuplicateInput,
    AmountMismatch,
    InvalidOutput,
}

pub struct Block {
    pub block_number: u64,
    pub previous_hash: Vec<u8>,
    pub merkle_root: Vec<u8>,
    pub transactions: Vec<Transaction>,
}

impl Block {

    pub fn new(
        block_number: u64,
        previous_hash: Vec<u8>,
        transactions: Vec<Transaction>
    ) -> Self {
        let merkel_root = merkle_root(&transactions);

        Block {
            block_number,
            previous_hash,
            merkle_root: merkel_root,
            transactions,
        }

    }

    pub fn hash (&self) -> Vec<u8> {
        let mut data = Vec::new();

        data.extend(&self.block_number.to_be_bytes());
        data.extend(&self.previous_hash);
        data.extend(&self.merkle_root);
        hash_bytes(&data)
    }
}