import os
import json
from telegram import Bot
import asyncio

class ArbitrageTelegramNotifier:
    def __init__(self, bot_token: str, chat_id: str):
        self.bot_token = bot_token
        self.chat_id = chat_id
        self.bot = Bot(token=bot_token)

    async def send_arbitrage_notification(
        self,
        profit_sol: float,
        pumpswap_price: float,
        meteora_price: float,
        transaction_signature: str = None
    ):
        message = self._format_message(
            profit_sol, pumpswap_price, meteora_price, transaction_signature
        )
        
        try:
            await self.bot.send_message(
                chat_id=self.chat_id,
                text=message,
                parse_mode='HTML'
            )
            print(f"Notification sent to Telegram: {profit_sol:.4f} SOL profit")
        except Exception as e:
            print(f"Failed to send Telegram notification: {e}")

    def _format_message(
        self,
        profit_sol: float,
        pumpswap_price: float,
        meteora_price: float,
        transaction_signature: str = None
    ) -> str:
        message = f"<b>Arbitrage Opportunity</b>\n\n"
        message += f"PumpSwap: 0.01 SOL -> {1000 * pumpswap_price:.2f} TOKEN\n"
        message += f"Meteora DLMM: {1000 * meteora_price:.2f} TOKEN -> 0.0101 SOL\n"
        message += f"Profit: <code>{profit_sol:.4f} SOL</code>\n\n"
        
        if transaction_signature:
            message += f"TX: https://solscan.io/tx/{transaction_signature}\n"
        else:
            message += f"Simulation mode\n"
        
        return message

    async def send_execution_result(
        self,
        success: bool,
        transaction_signature: str,
        profit_sol: float = None,
        error: str = None
    ):
        if success:
            message = f"<b>Trade Executed</b>\n\n"
            message += f"Profit: <code>{profit_sol:.4f} SOL</code>\n"
            message += f"TX: https://solscan.io/tx/{transaction_signature}"
        else:
            message = f"<b>Trade Failed</b>\n\n"
            message += f"Error: <code>{error}</code>\n"
            if transaction_signature:
                message += f"TX: https://solscan.io/tx/{transaction_signature}"
        
        try:
            await self.bot.send_message(
                chat_id=self.chat_id,
                text=message,
                parse_mode='HTML'
            )
        except Exception as e:
            print(f"Failed to send execution result: {e}")


def load_trades_from_file(filepath: str = "arbitrage_trades.json"):
    if not os.path.exists(filepath):
        return []
    
    with open(filepath, 'r') as f:
        return json.load(f)


async def main():
    bot_token = os.getenv("TELEGRAM_BOT_TOKEN")
    chat_id = os.getenv("TELEGRAM_CHAT_ID")
    
    if not bot_token or not chat_id:
        print("Error: Set TELEGRAM_BOT_TOKEN and TELEGRAM_CHAT_ID environment variables")
        return
    
    notifier = ArbitrageTelegramNotifier(bot_token, chat_id)
    
    trades = load_trades_from_file()
    
    if not trades:
        print("No trades found in arbitrage_trades.json")
        await notifier.send_arbitrage_notification(
            profit_sol=0.0123,
            pumpswap_price=0.00000123,
            meteora_price=0.00000135,
            transaction_signature=None
        )
    else:
        for trade in trades[-5:]:
            await notifier.send_arbitrage_notification(
                profit_sol=trade.get("profit_sol", 0),
                pumpswap_price=trade.get("pumpswap_price", 0),
                meteora_price=trade.get("meteora_price", 0),
                transaction_signature=trade.get("signature")
            )
            await asyncio.sleep(1)


if __name__ == "__main__":
    asyncio.run(main())
